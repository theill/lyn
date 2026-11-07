import AppKit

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
    return 1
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
