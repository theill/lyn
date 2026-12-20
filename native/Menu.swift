import AppKit
import UniformTypeIdentifiers
import UserNotifications

/// `english` in Lyn's interface language, from the bundle's Localizable.strings (made from
/// i18n/<language>.json by scripts/bundle.sh). Settings.swift has L() for the SwiftUI windows; the names differ so both can build together in native/tests.
func menuL(_ english: String) -> String {
    Bundle.main.localizedString(forKey: english, value: english, table: nil)
}

// The macOS menu bar. AppKit only, so loading it at startup doesn't bring in SwiftUI.
// Rust describes the menus (src/menu.rs); the actions stay in Rust's dispatcher.

struct MenuSpec: Decodable {
    let title: String
    let items: [MenuItemSpec]
    /// "window" makes this the Window menu, where AppKit lists open windows.
    let role: String?
}

struct MenuItemSpec: Decodable {
    let title: String?
    /// A Rust action, sent back through the callback.
    let action: Int?
    /// An AppKit action sent along the responder chain, such as "hide:".
    let selector: String?
    let key: String?
    let modifiers: [String]?
    /// "separator", "services", or "copy" / "paste", which go to a focused text field first.
    let role: String?
}

public typealias MenuCallback = @convention(c) (Int32, UnsafePointer<CChar>?) -> Void

// The terminal reads its own shortcuts from key events, where it handles keyboard
// layouts, braces and the physical plus key. The menu shows the same shortcuts, but when
// one is pressed in the terminal Lyn's item declines it and the menu reports the key as
// unhandled, so AppKit delivers it to the terminal and each shortcut runs exactly once.
// (A disabled item would not do: NSMenu still swallows a key that matches it.)
final class MenuTarget: NSObject {
    var callback: MenuCallback?
    /// True while AppKit matches a key press against the menu bar.
    var routingKey = false
    /// Set when one of Lyn's items left a key press to the terminal.
    var declined = false
    /// Whether the terminal (winit's window) is the key window.
    var terminalIsKey: () -> Bool = {
        NSApp.keyWindow.map { NSStringFromClass(type(of: $0)) == "WinitWindow" } ?? false
    }

    private func leaveToTerminal() -> Bool {
        if routingKey && terminalIsKey() { declined = true }
        return declined
    }

    @objc func run(_ item: NSMenuItem) {
        if leaveToTerminal() { return }
        callback?(Int32(item.tag), nil)
    }

    @objc func copyText(_ item: NSMenuItem) {
        if leaveToTerminal() { return }
        if let editor = NSApp.keyWindow?.firstResponder as? NSText { editor.copy(nil); return }
        callback?(Int32(item.tag), nil)
    }

    @objc func pasteText(_ item: NSMenuItem) {
        if leaveToTerminal() { return }
        if let editor = NSApp.keyWindow?.firstResponder as? NSText { editor.paste(nil); return }
        guard let text = NSPasteboard.general.string(forType: .string) else { return }
        text.withCString { callback?(Int32(item.tag), $0) }
    }
}

final class LynMainMenu: NSMenu {
    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        menuTarget.routingKey = true
        menuTarget.declined = false
        defer { menuTarget.routingKey = false; menuTarget.declined = false }
        let handled = super.performKeyEquivalent(with: event)
        return handled && !menuTarget.declined
    }
}

let menuTarget = MenuTarget()

private func keyEquivalent(_ key: String) -> String {
    let arrows: [String: Int] = ["left": NSLeftArrowFunctionKey, "right": NSRightArrowFunctionKey,
                                 "up": NSUpArrowFunctionKey, "down": NSDownArrowFunctionKey]
    if let code = arrows[key], let scalar = UnicodeScalar(code) { return String(Character(scalar)) }
    return key
}

private func modifierMask(_ names: [String]) -> NSEvent.ModifierFlags {
    var mask: NSEvent.ModifierFlags = []
    for name in names {
        switch name {
        case "cmd": mask.insert(.command)
        case "shift": mask.insert(.shift)
        case "alt": mask.insert(.option)
        case "ctrl": mask.insert(.control)
        default: break
        }
    }
    return mask
}

func buildMainMenu(_ specs: [MenuSpec]) -> NSMenu {
    let bar = LynMainMenu(title: "Main Menu")
    for spec in specs {
        let menu = NSMenu(title: spec.title)
        for entry in spec.items {
            switch entry.role {
            case "separator":
                menu.addItem(.separator())
                continue
            case "services":
                let item = NSMenuItem(title: entry.title ?? "Services", action: nil, keyEquivalent: "")
                let services = NSMenu(title: item.title)
                item.submenu = services
                NSApp.servicesMenu = services
                menu.addItem(item)
                continue
            default: break
            }
            let item = NSMenuItem(title: entry.title ?? "", action: nil, keyEquivalent: keyEquivalent(entry.key ?? ""))
            item.keyEquivalentModifierMask = modifierMask(entry.modifiers ?? (entry.key == nil ? [] : ["cmd"]))
            if let action = entry.action {
                item.tag = action
                item.target = menuTarget
                switch entry.role {
                case "copy": item.action = #selector(MenuTarget.copyText(_:))
                case "paste": item.action = #selector(MenuTarget.pasteText(_:))
                default: item.action = #selector(MenuTarget.run(_:))
                }
            } else if let selector = entry.selector {
                item.action = NSSelectorFromString(selector)
            }
            menu.addItem(item)
        }
        let holder = NSMenuItem(title: spec.title, action: nil, keyEquivalent: "")
        holder.submenu = menu
        bar.addItem(holder)
        if spec.role == "window" { NSApp.windowsMenu = menu }
    }
    return bar
}

@_cdecl("lyn_menu_install")
public func installMenu(_ json: UnsafePointer<CChar>?, _ callback: @escaping MenuCallback) -> Int32 {
    precondition(Thread.isMainThread)
    guard let json, let data = String(cString: json).data(using: .utf8),
          let specs = try? JSONDecoder().decode([MenuSpec].self, from: data) else { return 0 }
    menuTarget.callback = callback
    NSApp.mainMenu = buildMainMenu(specs)
    stayAwake()
    return 1
}

/// Held for as long as Lyn runs, so macOS doesn't put it in App Nap.
private var awake: NSObjectProtocol?

/// A terminal's work is the user's even when its window is covered: a build, a test
/// run or an agent in a hidden pane must not be slowed down. Left alone, macOS drops
/// every thread of an app hidden for about a minute to background priority (4, from
/// 31 and up), and on a busy Mac Lyn's output thread then waits milliseconds for a
/// processor. A user-initiated activity alone only lifts that to utility priority
/// (20); marking it latency-critical keeps the threads where they were. Lyn sleeps in
/// the kernel while its shells are quiet, so this costs no energy then, and the Mac
/// may still go to sleep.
private func stayAwake() {
    guard awake == nil else { return }
    awake = ProcessInfo.processInfo.beginActivity(
        options: [.userInitiatedAllowingIdleSystemSleep, .latencyCritical],
        reason: "Programs are running in the terminal")
}

/// Matches `Appearance::code`: 0 follows macOS, 1 is light, 2 is dark. Native panels
/// (Settings, Commands, the tab editor) and the window chrome follow it.
@_cdecl("lyn_set_appearance")
public func setAppearance(_ code: Int32) {
    precondition(Thread.isMainThread)
    switch code {
    case 1: NSApp.appearance = NSAppearance(named: .aqua)
    case 2: NSApp.appearance = NSAppearance(named: .darkAqua)
    default: NSApp.appearance = nil
    }
}

/// Double-clicking the empty part of Lyn's tab bar does what macOS does for a title
/// bar: Desktop & Dock › "Double-click a window's title bar to" Zoom (the default),
/// Fill, Minimize, or Do Nothing.
@_cdecl("lyn_title_bar_double_click")
public func titleBarDoubleClick() {
    precondition(Thread.isMainThread)
    guard let window = NSApp.keyWindow ?? NSApp.mainWindow else { return }
    let defaults = UserDefaults.standard
    switch defaults.string(forKey: "AppleActionOnDoubleClick") {
    case "None": return
    case "Minimize": window.performMiniaturize(nil)
    case "Maximize", "Fill": window.performZoom(nil)
    default:
        // Older systems kept only this flag.
        if defaults.bool(forKey: "AppleMiniaturizeOnDoubleClick") {
            window.performMiniaturize(nil)
        } else {
            window.performZoom(nil)
        }
    }
}

// MARK: Workspace files

public typealias PathCallback = @convention(c) (UnsafePointer<CChar>) -> Void

/// Files macOS asks Lyn to open: a double-clicked .lyn-workspace, one dropped on the Dock
/// icon, `open -a Lyn file`, or one picked in the Open panel.
final class DocumentOpener: NSObject {
    var callback: PathCallback?

    @objc func handleOpen(_ event: NSAppleEventDescriptor, withReply reply: NSAppleEventDescriptor) {
        guard let list = event.paramDescriptor(forKeyword: keyDirectObject) else { return }
        let items = list.descriptorType == typeAEList && list.numberOfItems > 0
            ? (1...list.numberOfItems).compactMap { list.atIndex($0) }
            : [list]
        for item in items {
            guard let url = item.coerce(toDescriptorType: typeFileURL)?.fileURLValue else { continue }
            send(url)
        }
    }

    func send(_ url: URL) {
        url.path.withCString { callback?($0) }
    }
}

let documentOpener = DocumentOpener()

private func installOpenHandler() {
    NSAppleEventManager.shared().setEventHandler(
        documentOpener, andSelector: #selector(DocumentOpener.handleOpen(_:withReply:)),
        forEventClass: AEEventClass(kCoreEventClass), andEventID: AEEventID(kAEOpenDocuments))
}

/// Called before the app starts. NSApplication installs its own open handler while it
/// finishes launching, and the file a launch was for arrives right after, so Lyn's
/// handler replaces it in willFinishLaunching (and right away, should that have passed).
@_cdecl("lyn_documents_listen")
public func listenForDocuments(_ callback: @escaping PathCallback) {
    precondition(Thread.isMainThread)
    documentOpener.callback = callback
    installOpenHandler()
    NotificationCenter.default.addObserver(
        forName: NSApplication.willFinishLaunchingNotification, object: nil, queue: nil
    ) { _ in installOpenHandler() }
}

private let workspaceType = UTType(filenameExtension: "lyn-workspace", conformingTo: .plainText) ?? .plainText

private func present(_ panel: NSSavePanel, _ done: @escaping (URL) -> Void) {
    let finish: (NSApplication.ModalResponse) -> Void = { response in
        if response == .OK, let url = panel.url { done(url) }
    }
    if let owner = NSApp.keyWindow ?? NSApp.mainWindow, owner.attachedSheet == nil {
        panel.beginSheetModal(for: owner, completionHandler: finish)
    } else {
        panel.begin(completionHandler: finish)
    }
}

/// File › Open Workspace…: the chosen file goes the same way as a double-clicked one.
@_cdecl("lyn_open_workspace_panel")
public func openWorkspacePanel(_ folder: UnsafePointer<CChar>?) {
    precondition(Thread.isMainThread)
    let panel = NSOpenPanel()
    panel.message = menuL("Choose a Lyn workspace to open its tabs.")
    panel.allowedContentTypes = [workspaceType]
    panel.allowsMultipleSelection = true
    panel.canChooseDirectories = false
    if let folder { panel.directoryURL = URL(fileURLWithPath: String(cString: folder), isDirectory: true) }
    present(panel) { _ in panel.urls.forEach(documentOpener.send) }
}

/// File › Save Workspace As…: Rust writes the file once a place is chosen.
@_cdecl("lyn_save_workspace_panel")
public func saveWorkspacePanel(_ folder: UnsafePointer<CChar>?, _ name: UnsafePointer<CChar>?,
                               _ callback: @escaping PathCallback) {
    precondition(Thread.isMainThread)
    let panel = NSSavePanel()
    panel.message = menuL("Double-click the saved file to open these tabs again.")
    panel.allowedContentTypes = [workspaceType]
    panel.canCreateDirectories = true
    panel.isExtensionHidden = false
    if let folder { panel.directoryURL = URL(fileURLWithPath: String(cString: folder), isDirectory: true) }
    if let name { panel.nameFieldStringValue = String(cString: name) }
    present(panel) { url in url.path.withCString { callback($0) } }
}

/// The real icon of a program running in a pane, drawn into `out` as `size`×`size`
/// premultiplied RGBA pixels. Looked up in order:
///   1. User icon in ~/Library/Application Support/Lyn/icons/<name>.{png,icns,jpg}
///   2. The app bundle the executable lives in
///   3. An installed macOS app matching the program name or a known CLI→app alias
///   4. Lyn's built-in vector icon catalog (126 icons covering 350+ CLIs & versioned names)
/// Returns 1 for an opaque image/app icon (Rust samples its background), 2 for a built-in
/// transparent vector badge (its curated tile RGB is written to `outBg`), or 0 when none.
@_cdecl("lyn_program_icon")
public func programIcon(
    _ name: UnsafePointer<CChar>, _ path: UnsafePointer<CChar>, _ size: Int32,
    _ out: UnsafeMutablePointer<UInt8>, _ outBg: UnsafeMutablePointer<UInt8>
) -> Int32 {
    precondition(Thread.isMainThread)
    let side = Int(size)
    guard side > 0 else { return 0 }
    let progName = String(cString: name)
    let progPath = String(cString: path)

    if let image = findProgramIcon(name: progName, path: progPath),
       let rep = NSBitmapImageRep(
           bitmapDataPlanes: nil, pixelsWide: side, pixelsHigh: side, bitsPerSample: 8,
           samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
           bytesPerRow: side * 4, bitsPerPixel: 32),
       let context = NSGraphicsContext(bitmapImageRep: rep)
    {
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = context
        context.imageInterpolation = .high
        image.draw(in: NSRect(x: 0, y: 0, width: side, height: side), from: .zero,
                   operation: .sourceOver, fraction: 1)
        NSGraphicsContext.restoreGraphicsState()
        if let pixels = rep.bitmapData {
            out.update(from: pixels, count: side * side * 4)
            return 1
        }
    }

    if renderBuiltInProgramIcon(name: progName, size: side, out: out, outBg: outBg) {
        return 2
    }
    return 0
}

private let cliAppAliases: [String: [String]] = [
    "claude": ["claude.app"],
    "code": ["visual studio code.app"],
    "code-insiders": ["visual studio code - insiders.app"],
    "subl": ["sublime text.app"],
    "cursor": ["cursor.app"],
    "zed": ["zed.app"],
    "docker": ["docker.app", "orbstack.app"],
    "docker-compose": ["docker.app", "orbstack.app"],
    "psql": ["postgres.app"],
    "postgres": ["postgres.app"],
    "tailscale": ["tailscale.app"],
    "xcodebuild": ["xcode.app"],
    "xcrun": ["xcode.app"],
    "op": ["1password.app"],
    "blender": ["blender.app"],
]

private func findProgramIcon(name: String, path: String) -> NSImage? {
    let cleanName = name.hasPrefix("-") ? String(name.drop(while: { $0 == "-" })) : name
    let lower = cleanName.lowercased()

    // 1. User overrides in ~/Library/Application Support/Lyn/icons/ always win.
    if !cleanName.isEmpty, !cleanName.contains("/") {
        let icons = URL(fileURLWithPath: NSHomeDirectory())
            .appendingPathComponent("Library/Application Support/Lyn/icons")
        let stripped = stripVersionSuffix(lower)
        let candidates = stripped == lower ? [cleanName, lower] : [cleanName, lower, stripped]
        var seen = Set<String>()
        for candidate in candidates where seen.insert(candidate).inserted {
            for ext in ["png", "icns", "jpg"] {
                if let image = NSImage(contentsOf: icons.appendingPathComponent("\(candidate).\(ext)")) {
                    return image
                }
            }
        }
    }

    // 2. App bundle containing the foreground executable.
    var url = URL(fileURLWithPath: path).resolvingSymlinksInPath()
    while !path.isEmpty && url.path != "/" {
        if url.pathExtension == "app", let bundle = Bundle(url: url),
           bundle.object(forInfoDictionaryKey: "CFBundleIconFile") != nil
            || bundle.object(forInfoDictionaryKey: "CFBundleIconName") != nil {
            return NSWorkspace.shared.icon(forFile: url.path)
        }
        url.deleteLastPathComponent()
    }

    // 3. Installed macOS app matching `<name>.app` or a known CLI→app alias.
    guard !lower.isEmpty, !lower.contains("/") else { return nil }
    var wantedApps = ["\(lower).app"]
    if let extra = cliAppAliases[lower] {
        wantedApps.append(contentsOf: extra)
    }
    let folders = [
        "/Applications",
        NSHomeDirectory() + "/Applications",
        "/System/Applications",
        "/Applications/Utilities",
    ]
    for folder in folders {
        guard let items = try? FileManager.default.contentsOfDirectory(atPath: folder) else { continue }
        for wanted in wantedApps {
            if let match = items.first(where: { $0.lowercased() == wanted }) {
                return NSWorkspace.shared.icon(forFile: folder + "/" + match)
            }
        }
    }
    return nil
}

/// Notifications for panes that need you: a program asked for one, or a long command
/// finished while you were elsewhere. Clicking one brings Lyn forward on that pane.
final class NotificationRelay: NSObject, UNUserNotificationCenterDelegate {
    static let shared = NotificationRelay()
    /// The pane of the last notification clicked, for Rust to pick up; 0 when none.
    var clickedPane: UInt64 = 0
    var authorized: Bool?
    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification,
                                withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void) {
        completionHandler([.banner, .sound])
    }
    func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse,
                                withCompletionHandler completionHandler: @escaping () -> Void) {
        if let pane = response.notification.request.content.userInfo["pane"] as? String, let id = UInt64(pane) {
            DispatchQueue.main.async {
                self.clickedPane = id
                NSApp.activate(ignoringOtherApps: true)
            }
        }
        completionHandler()
    }
}

/// Settings › Notifications › Play a sound; Rust sets it before each notification.
private var notificationSound = true

@_cdecl("lyn_notify_sound")
public func setNotificationSound(_ on: Int32) {
    notificationSound = on != 0
}

@_cdecl("lyn_notify")
public func notify(_ title: UnsafePointer<CChar>, _ body: UnsafePointer<CChar>, _ pane: UInt64) {
    // Only a bundled app may post notifications; a bare binary would crash here.
    guard Bundle.main.bundleIdentifier != nil else { return }
    let title = String(cString: title), body = String(cString: body)
    let center = UNUserNotificationCenter.current()
    center.delegate = NotificationRelay.shared
    let post = {
        let content = UNMutableNotificationContent()
        content.title = title
        content.body = body
        content.sound = notificationSound ? .default : nil
        content.userInfo = ["pane": String(pane)]
        center.add(UNNotificationRequest(identifier: UUID().uuidString, content: content, trigger: nil))
    }
    if NotificationRelay.shared.authorized == true {
        post()
        return
    }
    center.requestAuthorization(options: [.alert, .sound]) { granted, _ in
        DispatchQueue.main.async { NotificationRelay.shared.authorized = granted }
        if granted { post() }
    }
}

@_cdecl("lyn_take_notification_click")
public func takeNotificationClick() -> UInt64 {
    precondition(Thread.isMainThread)
    let pane = NotificationRelay.shared.clickedPane
    NotificationRelay.shared.clickedPane = 0
    return pane
}

/// Draws `text` (an emoji, or an emoji sequence) with Apple Color Emoji into `out` as
/// `width`×`height` premultiplied RGBA pixels, centred, for the terminal to show in
/// place of a glyph its own text engine can't colour. Returns 0 if nothing was drawn.
@_cdecl("lyn_render_emoji")
public func renderEmoji(_ text: UnsafePointer<CChar>, _ width: Int32, _ height: Int32,
                        _ out: UnsafeMutablePointer<UInt8>) -> Int32 {
    precondition(Thread.isMainThread)
    let (w, h) = (Int(width), Int(height))
    guard w > 0, h > 0,
          let rep = NSBitmapImageRep(
              bitmapDataPlanes: nil, pixelsWide: w, pixelsHigh: h, bitsPerSample: 8,
              samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
              bytesPerRow: w * 4, bitsPerPixel: 32),
          let context = NSGraphicsContext(bitmapImageRep: rep),
          let font = NSFont(name: "Apple Color Emoji", size: CGFloat(min(h, w)) * 0.8)
    else { return 0 }
    let string = NSAttributedString(string: String(cString: text), attributes: [.font: font])
    let size = string.size()
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = context
    string.draw(at: NSPoint(x: (CGFloat(w) - size.width) / 2, y: (CGFloat(h) - size.height) / 2))
    NSGraphicsContext.restoreGraphicsState()
    guard let pixels = rep.bitmapData else { return 0 }
    out.update(from: pixels, count: w * h * 4)
    return 1
}

/// Decodes an image (PNG, JPEG, GIF, HEIC…) a program sent inline and draws it into
/// `out` as `width`×`height` premultiplied RGBA pixels. Returns 0 if it can't be read.
@_cdecl("lyn_decode_image")
public func decodeImage(_ bytes: UnsafePointer<UInt8>, _ length: Int, _ width: Int32, _ height: Int32,
                        _ out: UnsafeMutablePointer<UInt8>) -> Int32 {
    precondition(Thread.isMainThread)
    let (w, h) = (Int(width), Int(height))
    guard w > 0, h > 0, let image = NSImage(data: Data(bytes: bytes, count: length)),
          let rep = NSBitmapImageRep(
              bitmapDataPlanes: nil, pixelsWide: w, pixelsHigh: h, bitsPerSample: 8,
              samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
              bytesPerRow: w * 4, bitsPerPixel: 32),
          let context = NSGraphicsContext(bitmapImageRep: rep)
    else { return 0 }
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = context
    context.imageInterpolation = .high
    image.draw(in: NSRect(x: 0, y: 0, width: w, height: h), from: .zero, operation: .copy, fraction: 1)
    NSGraphicsContext.restoreGraphicsState()
    guard let pixels = rep.bitmapData else { return 0 }
    out.update(from: pixels, count: w * h * 4)
    return 1
}

// MARK: Native popup menu

struct PopupItemSpec: Decodable {
    let id: Int?
    let title: String?
    let separator: Bool?
    let symbol: String?
    let submenu: [PopupItemSpec]?
}

final class PopupMenuTarget: NSObject {
    var chosen: Int32 = -1
    @objc func pick(_ item: NSMenuItem) {
        chosen = Int32(item.tag)
    }
}

func buildPopupMenu(_ specs: [PopupItemSpec], target: PopupMenuTarget) -> NSMenu {
    let menu = NSMenu(title: "")
    menu.autoenablesItems = false
    for spec in specs {
        if spec.separator == true {
            menu.addItem(.separator())
            continue
        }
        let item = NSMenuItem(title: spec.title ?? "", action: nil, keyEquivalent: "")
        if let symbol = spec.symbol {
            item.image = NSImage(systemSymbolName: symbol, accessibilityDescription: nil)
        }
        if let children = spec.submenu {
            item.submenu = buildPopupMenu(children, target: target)
        } else if let id = spec.id {
            item.tag = id
            item.target = target
            item.action = #selector(PopupMenuTarget.pick(_:))
        }
        menu.addItem(item)
    }
    return menu
}

public typealias PopupCallback = @convention(c) (Int32) -> Void

/// Shows a native macOS popup menu at the current mouse location on the next main-queue
/// turn (outside egui's layout/paint pass) and calls `callback` with the chosen item id
/// (or -1 if dismissed without choosing).
@_cdecl("lyn_popup_menu")
public func showPopupMenu(_ json: UnsafePointer<CChar>?, _ callback: @escaping PopupCallback) -> Int32 {
    precondition(Thread.isMainThread)
    guard let json,
          let data = String(cString: json).data(using: .utf8),
          let specs = try? JSONDecoder().decode([PopupItemSpec].self, from: data)
    else { return 0 }
    var point = NSEvent.mouseLocation
    point.y -= 6
    NativeTooltipController.shared.suppressAndHide()
    DispatchQueue.main.async {
        let target = PopupMenuTarget()
        let menu = buildPopupMenu(specs, target: target)
        menu.popUp(positioning: nil, at: point, in: nil)
        callback(target.chosen)
    }
    return 1
}

// MARK: Native tooltips

/// A non-activating floating panel that displays native macOS tooltips using AppKit's
/// `.toolTip` vibrancy material and `NSFont.toolTipsFont`.
final class TooltipPanel: NSPanel {
    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }
}

final class TooltipEffectView: NSVisualEffectView {
    override func viewDidChangeEffectiveAppearance() {
        super.viewDidChangeEffectiveAppearance()
        updateBorder()
    }

    func updateBorder() {
        let dark = effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua
        layer?.borderWidth = 0.5
        layer?.borderColor = (dark
            ? NSColor.white.withAlphaComponent(0.14)
            : NSColor.black.withAlphaComponent(0.10)).cgColor
    }
}

func formatTooltipText(_ text: String) -> NSAttributedString {
    let font = NSFont.toolTipsFont(ofSize: 0)
    let lines = text.split(separator: "\n", omittingEmptySubsequences: false).map(String.init)
    let paragraph = NSMutableParagraphStyle()
    paragraph.lineBreakMode = .byWordWrapping
    paragraph.lineSpacing = lines.count > 1 ? 2.0 : 0.0
    let result = NSMutableAttributedString()
    for (index, line) in lines.enumerated() {
        if index > 0 {
            result.append(NSAttributedString(string: "\n"))
        }
        let color: NSColor = index == 0 ? .labelColor : .secondaryLabelColor
        result.append(NSAttributedString(
            string: line,
            attributes: [
                .font: font,
                .foregroundColor: color,
                .paragraphStyle: paragraph,
            ]
        ))
    }
    return result
}

/// Computes the screen origin for a tooltip anchored to `anchor`, clamped inside `visibleFrame`.
func computeTooltipOrigin(
    anchor: NSRect,
    mouse: NSPoint,
    tipSize: NSSize,
    visibleFrame: NSRect
) -> NSPoint {
    let margin: CGFloat = 8
    let gap: CGFloat = 6
    let bounds = visibleFrame.insetBy(dx: margin, dy: margin)
    // Small buttons center the tooltip beneath themselves; wide elements (tabs, journal rows)
    // anchor near the pointer so the tooltip stays close to where the user is looking.
    let rawX: CGFloat = anchor.width <= 96
        ? anchor.midX - tipSize.width / 2
        : mouse.x - min(24, tipSize.width / 3)
    let maxX = max(bounds.minX, bounds.maxX - tipSize.width)
    let x = min(max(rawX, bounds.minX), maxX)
    let belowY = anchor.minY - gap - tipSize.height
    let aboveY = anchor.maxY + gap
    let rawY = belowY >= bounds.minY ? belowY : aboveY
    let maxY = max(bounds.minY, bounds.maxY - tipSize.height)
    let y = min(max(rawY, bounds.minY), maxY)
    return NSPoint(x: x.rounded(), y: y.rounded())
}

struct TooltipRequest: Equatable {
    let text: String
    let x: Int
    let y: Int
    let w: Int
    let h: Int
    var rawRect: NSRect { NSRect(x: x, y: y, width: w, height: h) }
}

final class NativeTooltipController {
    static let shared = NativeTooltipController()

    private var panel: TooltipPanel?
    private var effectView: TooltipEffectView?
    private var label: NSTextField?
    private var timer: Timer?
    private var current: TooltipRequest?
    private var suppressed: TooltipRequest?
    private var lastVisibleAt: CFAbsoluteTime = 0
    private var monitorsInstalled = false

    private var initialDelay: TimeInterval {
        if let ms = UserDefaults.standard.object(forKey: "NSInitialToolTipDelay") as? NSNumber {
            let seconds = ms.doubleValue / 1000.0
            if seconds >= 0.05 && seconds <= 5.0 { return seconds }
        }
        return 0.55
    }

    private func installMonitorsIfNeeded() {
        guard !monitorsInstalled else { return }
        monitorsInstalled = true
        NSEvent.addLocalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown, .otherMouseDown, .keyDown, .scrollWheel]) { [weak self] event in
            self?.suppressAndHide()
            return event
        }
        NotificationCenter.default.addObserver(
            forName: NSApplication.didResignActiveNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.hide(immediate: true)
        }
    }

    private func ensurePanel() -> (TooltipPanel, TooltipEffectView, NSTextField) {
        if let panel, let effectView, let label {
            return (panel, effectView, label)
        }
        let cornerRadius: CGFloat
        if #available(macOS 26.0, *) { cornerRadius = 8 } else { cornerRadius = 6 }

        let panel = TooltipPanel(
            contentRect: NSRect(x: 0, y: 0, width: 100, height: 24),
            styleMask: [.borderless, .nonactivatingPanel],
            backing: .buffered,
            defer: false
        )
        panel.level = NSWindow.Level(rawValue: NSWindow.Level.popUpMenu.rawValue + 1)
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = true
        panel.ignoresMouseEvents = true
        panel.hidesOnDeactivate = true
        panel.isReleasedWhenClosed = false
        panel.animationBehavior = .none
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .ignoresCycle, .transient]

        let effect = TooltipEffectView(frame: .zero)
        effect.material = .toolTip
        effect.blendingMode = .behindWindow
        effect.state = .active
        effect.wantsLayer = true
        effect.layer?.cornerRadius = cornerRadius
        effect.layer?.cornerCurve = .continuous
        effect.layer?.masksToBounds = true
        effect.updateBorder()

        let field = NSTextField(wrappingLabelWithString: "")
        field.isEditable = false
        field.isSelectable = false
        field.drawsBackground = false
        field.isBezeled = false
        field.lineBreakMode = .byWordWrapping
        field.maximumNumberOfLines = 0
        field.preferredMaxLayoutWidth = 320
        effect.addSubview(field)

        panel.contentView = effect
        self.panel = panel
        self.effectView = effect
        self.label = field
        return (panel, effect, field)
    }

    func update(_ request: TooltipRequest?) {
        installMonitorsIfNeeded()
        guard let request, !request.text.isEmpty else {
            current = nil
            suppressed = nil
            hide(immediate: false)
            return
        }
        if request == suppressed {
            return
        }
        if request == current {
            return
        }
        suppressed = nil
        current = request
        timer?.invalidate()
        timer = nil

        guard NSApp.isActive else {
            hide(immediate: true)
            return
        }

        let alreadyVisible = panel?.isVisible == true && (panel?.alphaValue ?? 0) > 0.05
        let recentlyVisible = (CFAbsoluteTimeGetCurrent() - lastVisibleAt) < 0.28
        if alreadyVisible {
            present(request, animate: false)
        } else {
            let delay = recentlyVisible ? 0.12 : initialDelay
            timer = Timer.scheduledTimer(withTimeInterval: delay, repeats: false) { [weak self] _ in
                guard let self, self.current == request, NSApp.isActive else { return }
                self.present(request, animate: true)
            }
        }
    }

    func suppressAndHide() {
        suppressed = current
        hide(immediate: true)
    }

    func hide(immediate: Bool) {
        timer?.invalidate()
        timer = nil
        guard let panel, panel.isVisible else { return }
        lastVisibleAt = CFAbsoluteTimeGetCurrent()
        if immediate {
            panel.orderOut(nil)
            panel.alphaValue = 0
        } else {
            NSAnimationContext.runAnimationGroup({ ctx in
                ctx.duration = 0.08
                panel.animator().alphaValue = 0
            }, completionHandler: { [weak self] in
                guard let self, self.current == nil else { return }
                self.panel?.orderOut(nil)
            })
        }
    }

    private func windowUnderMouse() -> NSWindow? {
        let mouse = NSEvent.mouseLocation
        let number = NSWindow.windowNumber(at: mouse, belowWindowWithWindowNumber: 0)
        if let win = NSApp.windows.first(where: { $0.windowNumber == number && $0 !== panel }) {
            return win
        }
        return NSApp.keyWindow ?? NSApp.mainWindow
    }

    private func present(_ request: TooltipRequest, animate: Bool) {
        guard let owner = windowUnderMouse(),
              owner.attachedSheet == nil,
              let contentView = owner.contentView else {
            return
        }
        let (panel, effect, field) = ensurePanel()
        panel.appearance = NSApp.appearance

        let attributed = formatTooltipText(request.text)
        let multiline = request.text.contains("\n")
        let padX: CGFloat = multiline ? 10 : 8
        let padY: CGFloat = multiline ? 6 : 4
        let maxTextWidth: CGFloat = 320

        field.attributedStringValue = attributed
        field.preferredMaxLayoutWidth = maxTextWidth
        let fitted = field.sizeThatFits(NSSize(width: maxTextWidth, height: 400))
        let textWidth = ceil(min(maxTextWidth, fitted.width))
        let textHeight = ceil(fitted.height)
        let panelSize = NSSize(width: textWidth + padX * 2, height: textHeight + padY * 2)

        field.frame = NSRect(x: padX, y: padY, width: textWidth, height: textHeight)
        effect.frame = NSRect(origin: .zero, size: panelSize)
        effect.updateBorder()

        let bounds = contentView.bounds
        let rect = request.rawRect
        let localRect = contentView.isFlipped
            ? rect
            : NSRect(x: rect.minX, y: bounds.height - rect.maxY, width: rect.width, height: rect.height)
        let windowRect = contentView.convert(localRect, to: nil)
        let anchorScreen = owner.convertToScreen(windowRect)
        let mouse = NSEvent.mouseLocation
        let screenFrame = (owner.screen ?? NSScreen.screens.first(where: { $0.frame.contains(mouse) }) ?? NSScreen.main)?.visibleFrame
            ?? NSRect(x: 0, y: 0, width: 1440, height: 900)
        let origin = computeTooltipOrigin(
            anchor: anchorScreen,
            mouse: mouse,
            tipSize: panelSize,
            visibleFrame: screenFrame
        )

        panel.setFrame(NSRect(origin: origin, size: panelSize), display: true)
        panel.invalidateShadow()
        lastVisibleAt = CFAbsoluteTimeGetCurrent()

        if animate && !panel.isVisible {
            panel.alphaValue = 0
            panel.orderFront(nil)
            NSAnimationContext.runAnimationGroup { ctx in
                ctx.duration = 0.12
                panel.animator().alphaValue = 1
            }
        } else {
            panel.alphaValue = 1
            panel.orderFront(nil)
        }
    }
}

/// Sets or clears the native macOS tooltip for the currently hovered element.
@_cdecl("lyn_tooltip_set")
public func setTooltip(
    _ text: UnsafePointer<CChar>?,
    _ x: Double, _ y: Double, _ w: Double, _ h: Double
) {
    precondition(Thread.isMainThread)
    guard let text else {
        NativeTooltipController.shared.update(nil)
        return
    }
    let string = String(cString: text)
    if string.isEmpty {
        NativeTooltipController.shared.update(nil)
        return
    }
    let request = TooltipRequest(
        text: string,
        x: Int(x.rounded()),
        y: Int(y.rounded()),
        w: Int(w.rounded()),
        h: Int(h.rounded())
    )
    NativeTooltipController.shared.update(request)
}

// MARK: Native alert sheets

struct DialogSpec: Decodable {
    let id: String
    let title: String
    let message: String
    let confirm: String
    let cancel: String?
    let preview: String?
    let style: String?
    let progress: Bool?
}

public typealias DialogCallback = @convention(c) (UnsafePointer<CChar>, Int32) -> Void

final class PreviewBoxView: NSView {
    override func viewDidChangeEffectiveAppearance() {
        super.viewDidChangeEffectiveAppearance()
        updateColors()
    }

    func updateColors() {
        let dark = effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua
        layer?.backgroundColor = (dark
            ? NSColor.white.withAlphaComponent(0.06)
            : NSColor.black.withAlphaComponent(0.04)).cgColor
        layer?.borderColor = (dark
            ? NSColor.white.withAlphaComponent(0.12)
            : NSColor.black.withAlphaComponent(0.10)).cgColor
        layer?.borderWidth = 0.5
    }
}

func makeDialogPreview(_ text: String) -> NSView {
    let width: CGFloat = 264
    let font = NSFont.monospacedSystemFont(ofSize: 11.5, weight: .regular)
    let measured = (text as NSString).boundingRect(
        with: NSSize(width: width - 20, height: 1000),
        options: [.usesLineFragmentOrigin, .usesFontLeading],
        attributes: [.font: font]
    )
    let height = min(max(ceil(measured.height) + 18, 44), 148)

    let container = PreviewBoxView(frame: NSRect(x: 0, y: 0, width: width, height: height))
    container.wantsLayer = true
    container.layer?.cornerRadius = 8
    container.layer?.cornerCurve = .continuous
    container.layer?.masksToBounds = true
    container.updateColors()

    let scroll = NSScrollView(frame: container.bounds)
    scroll.autoresizingMask = [.width, .height]
    scroll.hasVerticalScroller = height >= 148
    scroll.hasHorizontalScroller = false
    scroll.drawsBackground = false
    scroll.borderType = .noBorder
    scroll.autohidesScrollers = true

    let textView = NSTextView(frame: scroll.bounds)
    textView.isEditable = false
    textView.isSelectable = true
    textView.drawsBackground = false
    textView.font = font
    textView.textColor = .labelColor
    textView.textContainerInset = NSSize(width: 8, height: 6)
    textView.textContainer?.widthTracksTextView = true
    textView.isHorizontallyResizable = false
    textView.isVerticallyResizable = true
    textView.autoresizingMask = [.width]
    textView.string = text

    scroll.documentView = textView
    container.addSubview(scroll)
    return container
}

func buildAlert(_ spec: DialogSpec) -> NSAlert {
    let alert = NSAlert()
    alert.messageText = spec.title
    alert.informativeText = spec.message
    alert.alertStyle = spec.style == "warning" ? .warning : .informational

    let primary = alert.addButton(withTitle: spec.confirm)
    primary.keyEquivalent = "\r"
    if let cancel = spec.cancel, !cancel.isEmpty {
        let secondary = alert.addButton(withTitle: cancel)
        secondary.keyEquivalent = "\u{1b}"
    }

    if let preview = spec.preview, !preview.isEmpty {
        alert.accessoryView = makeDialogPreview(preview)
    } else if spec.progress == true {
        let indicator = NSProgressIndicator(frame: NSRect(x: 0, y: 0, width: 228, height: 16))
        indicator.style = .bar
        indicator.isIndeterminate = true
        indicator.startAnimation(nil)
        alert.accessoryView = indicator
    }
    return alert
}

private final class ActiveDialog {
    let id: String
    let alert: NSAlert
    weak var owner: NSWindow?
    var dismissedByCode = false

    init(id: String, alert: NSAlert, owner: NSWindow?) {
        self.id = id
        self.alert = alert
        self.owner = owner
    }
}

private var activeDialog: ActiveDialog?

@_cdecl("lyn_dialog_show")
public func showDialog(_ json: UnsafePointer<CChar>?, _ callback: @escaping DialogCallback) -> Int32 {
    precondition(Thread.isMainThread)
    guard activeDialog == nil,
          let json,
          let data = String(cString: json).data(using: .utf8),
          let spec = try? JSONDecoder().decode(DialogSpec.self, from: data)
    else { return 0 }

    NativeTooltipController.shared.suppressAndHide()
    let alert = buildAlert(spec)
    let owner = NSApp.keyWindow
        ?? NSApp.mainWindow
        ?? NSApp.windows.first(where: { NSStringFromClass(type(of: $0)) == "WinitWindow" && $0.isVisible })
    let state = ActiveDialog(id: spec.id, alert: alert, owner: (owner?.attachedSheet == nil) ? owner : nil)
    activeDialog = state

    DispatchQueue.main.async {
        guard activeDialog === state else { return }
        let finish: (NSApplication.ModalResponse) -> Void = { response in
            if activeDialog === state {
                activeDialog = nil
            }
            let code: Int32 = state.dismissedByCode ? -1 : (response == .alertFirstButtonReturn ? 1 : 0)
            spec.id.withCString { callback($0, code) }
        }
        if let owner = state.owner, owner.attachedSheet == nil {
            alert.beginSheetModal(for: owner, completionHandler: finish)
        } else {
            NSApp.activate(ignoringOtherApps: true)
            let response = alert.runModal()
            finish(response)
        }
    }
    return 1
}

@_cdecl("lyn_dialog_dismiss")
public func dismissDialog(_ id: UnsafePointer<CChar>?) {
    precondition(Thread.isMainThread)
    guard let state = activeDialog else { return }
    if let id {
        let wanted = String(cString: id)
        if !wanted.isEmpty && state.id != wanted { return }
    }
    state.dismissedByCode = true
    if let owner = state.owner {
        owner.endSheet(state.alert.window, returnCode: .abort)
    } else {
        NSApp.abortModal()
    }
}
