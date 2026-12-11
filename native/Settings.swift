import AppKit
import SwiftUI

/// `english` in Lyn's interface language, from the bundle's Localizable.strings (made from
/// i18n/<language>.json by scripts/bundle.sh), with each `{name}` replaced by its value.
/// SwiftUI literals such as Text("Shell") are looked up by themselves; this is for Strings.
func L(_ english: String, _ values: [String: String] = [:]) -> String {
    var text = Bundle.main.localizedString(forKey: english, value: english, table: nil)
    for (name, value) in values { text = text.replacingOccurrences(of: "{\(name)}", with: value) }
    return text
}

// This library is loaded on first use. The terminal and its startup path stay in Rust.
public typealias SaveSettings = @convention(c) (Double, UInt64, UnsafePointer<CChar>?, Int32, Int32, Int32) -> Int32

/// Matches `Appearance::code` in src/settings.rs.
enum AppearanceChoice: Int32, CaseIterable, Identifiable {
    case system = 0, light = 1, dark = 2
    var id: Int32 { rawValue }
    var title: String {
        switch self { case .system: return L("System"); case .light: return L("Light"); case .dark: return L("Dark") }
    }
}

/// The languages Lyn speaks, each in its own name; `code` is the .lproj name (src/i18n.rs).
let interfaceLanguages: [(code: String, name: String)] = [
    ("en", "English"), ("da", "Dansk"), ("ja", "日本語"), ("de", "Deutsch"), ("fr", "Français"), ("es", "Español"),
    ("ko", "한국어"), ("it", "Italiano"), ("nl", "Nederlands"), ("sv", "Svenska"), ("nb", "Norsk bokmål"),
    ("pt-BR", "Português (Brasil)"),
]

/// Lyn's own language choice: macOS's per-app AppleLanguages, the setting System Settings ›
/// General › Language & Region › Applications writes. "" follows the Mac.
func chosenLanguage() -> String {
    let domain = Bundle.main.bundleIdentifier ?? ProcessInfo.processInfo.processName
    guard let first = (UserDefaults.standard.persistentDomain(forName: domain)?["AppleLanguages"] as? [String])?.first
    else { return "" }
    let base = first.split(whereSeparator: { $0 == "-" || $0 == "_" }).first.map(String.init)?.lowercased() ?? ""
    let code = base == "pt" ? "pt-BR" : (base == "no" || base == "nn") ? "nb" : base
    return interfaceLanguages.contains { $0.code == code } ? code : ""
}

/// The choice Lyn started with, so Settings can tell when a restart would change something.
let launchLanguage = chosenLanguage()

/// Asks Rust to quit the normal way and open Lyn again (see lyn_settings_on_restart).
private var restartLyn: (@convention(c) () -> Void)?

@_cdecl("lyn_settings_on_restart")
public func onRestart(_ callback: @escaping @convention(c) () -> Void) {
    restartLyn = callback
}

final class SettingsModel: ObservableObject {
    @Published var language = launchLanguage
    @Published var fontSize: Double = 14
    @Published var scrollback: UInt64 = 20_000
    @Published var shell = "/bin/zsh"
    @Published var shellDraft = "/bin/zsh"
    @Published var showHistory = true
    @Published var optionAsAlt = false
    @Published var appearance = AppearanceChoice.system
    @Published var error: String?
    var save: SaveSettings?

    func sync(_ size: Double, _ lines: UInt64, _ path: String, _ history: Bool, _ alt: Bool, _ look: Int32 = 0) {
        fontSize = size; scrollback = lines; shell = path; shellDraft = path
        showHistory = history; optionAsAlt = alt; appearance = AppearanceChoice(rawValue: look) ?? .system
        error = nil
    }

    @discardableResult func commit() -> Bool {
        guard let save else { return false }
        let result = shell.withCString { save(fontSize, scrollback, $0, showHistory ? 1 : 0, optionAsAlt ? 1 : 0, appearance.rawValue) }
        if result == 0 {
            error = L("Couldn't save your settings. Check that Lyn can write to its Application Support folder, then try again.")
            return false
        }
        error = nil
        return true
    }

    func applyShell() {
        let path = shellDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        var directory: ObjCBool = false
        guard path.hasPrefix("/"), FileManager.default.fileExists(atPath: path, isDirectory: &directory),
              !directory.boolValue, FileManager.default.isExecutableFile(atPath: path) else {
            error = L("Enter the full path to an executable shell, such as /bin/zsh.")
            return
        }
        let previous = shell
        shell = path
        if commit() { shellDraft = path } else { shell = previous }
    }

    func fontBinding() -> Binding<Double> {
        Binding(get: { self.fontSize }, set: { value in
            let old = self.fontSize; self.fontSize = value
            if !self.commit() { self.fontSize = old }
        })
    }
    func historyBinding() -> Binding<Bool> {
        Binding(get: { self.showHistory }, set: { value in
            let old = self.showHistory; self.showHistory = value
            if !self.commit() { self.showHistory = old }
        })
    }
    func altBinding() -> Binding<Bool> {
        Binding(get: { self.optionAsAlt }, set: { value in
            let old = self.optionAsAlt; self.optionAsAlt = value
            if !self.commit() { self.optionAsAlt = old }
        })
    }
    func appearanceBinding() -> Binding<AppearanceChoice> {
        Binding(get: { self.appearance }, set: { value in
            let old = self.appearance; self.appearance = value
            if !self.commit() { self.appearance = old }
        })
    }
    func languageBinding() -> Binding<String> {
        Binding(get: { self.language }, set: { value in
            self.language = value
            if value.isEmpty {
                UserDefaults.standard.removeObject(forKey: "AppleLanguages")
            } else {
                UserDefaults.standard.set([value], forKey: "AppleLanguages")
            }
        })
    }
    var canRestart: Bool { restartLyn != nil && Bundle.main.bundleURL.pathExtension == "app" }
    func restart() { restartLyn?() }
    func openLanguageSettings() {
        // macOS 13 and later; older systems open the Language & Region pane.
        let modern = URL(string: "x-apple.systempreferences:com.apple.Localization-Settings.extension")!
        let legacy = URL(fileURLWithPath: "/System/Library/PreferencePanes/Localization.prefPane")
        if #available(macOS 13.0, *) { NSWorkspace.shared.open(modern) } else { NSWorkspace.shared.open(legacy) }
    }
    func scrollbackBinding() -> Binding<UInt64> {
        Binding(get: { self.scrollback }, set: { value in
            let old = self.scrollback; self.scrollback = value
            if !self.commit() { self.scrollback = old }
        })
    }
}

enum SettingsSection: String, CaseIterable, Identifiable {
    case appearance = "Appearance", terminal = "Terminal", keyboard = "Keyboard"
    var id: String { rawValue }
    var title: String {
        switch self { case .appearance: return L("Appearance"); case .terminal: return L("Terminal"); case .keyboard: return L("Keyboard") }
    }
    var symbol: String {
        switch self { case .appearance: return "paintpalette"; case .terminal: return "terminal"; case .keyboard: return "keyboard" }
    }
    var subtitle: String {
        switch self {
        case .appearance: return L("Make room for the way you work.")
        case .terminal: return L("Your shell. Your history.")
        case .keyboard: return L("Keep your hands on the keyboard.")
        }
    }
}

struct SidebarMaterial: NSViewRepresentable {
    func makeNSView(context: Context) -> NSVisualEffectView {
        let view = NSVisualEffectView()
        view.material = .sidebar; view.blendingMode = .behindWindow; view.state = .followsWindowActiveState
        return view
    }
    func updateNSView(_ view: NSVisualEffectView, context: Context) {}
}

struct GlassSidebar: ViewModifier {
    @ViewBuilder func body(content: Content) -> some View {
        if #available(macOS 26.0, *) {
            content.glassEffect(.regular, in: RoundedRectangle(cornerRadius: 20))
        } else {
            content.background(SidebarMaterial()).clipShape(RoundedRectangle(cornerRadius: 16))
        }
    }
}

struct SettingsView: View {
    @ObservedObject var model: SettingsModel
    @State private var selection = SettingsSection.appearance
    @Environment(\.colorScheme) private var scheme
    // The text preview uses the terminal's own palette (src/theme.rs).
    private var dark: Bool { scheme == .dark }
    private var accent: Color { dark ? Color(red: 0.58, green: 0.74, blue: 0.91) : Color(red: 0.16, green: 0.41, blue: 0.67) }
    private var previewGreen: Color { dark ? Color(red: 0.61, green: 0.77, blue: 0.66) : Color(red: 0.16, green: 0.48, blue: 0.30) }
    private var previewText: Color { dark ? Color(red: 0.86, green: 0.89, blue: 0.93) : Color(red: 0.13, green: 0.16, blue: 0.20) }
    private var previewMuted: Color { dark ? Color(red: 0.56, green: 0.63, blue: 0.71) : Color(red: 0.38, green: 0.44, blue: 0.51) }
    private var previewBackground: Color { dark ? Color(red: 0.09, green: 0.114, blue: 0.153) : Color(red: 0.976, green: 0.98, blue: 0.984) }

    var body: some View {
        HStack(spacing: 0) {
            VStack(alignment: .leading, spacing: 24) {
                HStack(spacing: 10) {
                    if let path = Bundle.main.path(forResource: "Lyn", ofType: "icns"), let icon = NSImage(contentsOfFile: path) {
                        Image(nsImage: icon).resizable().frame(width: 38, height: 38)
                    } else {
                        Image(systemName: "bolt.fill").font(.system(size: 28)).foregroundColor(accent)
                    }
                    VStack(alignment: .leading, spacing: 2) {
                        Text("Lyn").font(.system(size: 17, weight: .semibold))
                        Text("Settings").font(.system(size: 12)).foregroundStyle(.secondary)
                    }
                }.padding(.horizontal, 12).padding(.top, 12)
                VStack(spacing: 5) {
                    ForEach(SettingsSection.allCases) { section in
                        Button { selection = section } label: {
                            HStack(spacing: 10) {
                                Image(systemName: section.symbol).font(.system(size: 15)).frame(width: 20)
                                Text(section.title).font(.system(size: 13, weight: selection == section ? .semibold : .regular))
                                Spacer(minLength: 0)
                            }
                            .foregroundColor(selection == section ? .primary : .secondary)
                            .padding(.horizontal, 12).padding(.vertical, 11)
                            .background(selection == section ? Color.primary.opacity(0.09) : Color.clear)
                            .clipShape(RoundedRectangle(cornerRadius: 9))
                            .contentShape(Rectangle())
                        }.buttonStyle(.plain).accessibilityAddTraits(selection == section ? .isSelected : [])
                    }
                }
                Spacer()
                Text("Lyn \(Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "")")
                    .font(.system(size: 11)).foregroundStyle(.tertiary).padding(12)
            }
            .padding(10).frame(width: 196).modifier(GlassSidebar())
            .padding(.leading, 12).padding(.top, 42).padding(.bottom, 12)

            VStack(alignment: .leading, spacing: 0) {
                VStack(alignment: .leading, spacing: 6) {
                    Text(selection.title).font(.system(size: 25, weight: .semibold))
                    Text(selection.subtitle).font(.system(size: 13)).foregroundStyle(.secondary)
                }.padding(.bottom, 26)
                ScrollView {
                    VStack(alignment: .leading, spacing: 24) {
                        switch selection {
                        case .appearance: appearance
                        case .terminal: terminal
                        case .keyboard: keyboard
                        }
                        if let error = model.error {
                            Label(error, systemImage: "exclamationmark.circle")
                                .font(.system(size: 12)).foregroundColor(.red)
                                .fixedSize(horizontal: false, vertical: true)
                                .accessibilityLabel(L("Settings error: {error}", ["error": error]))
                        }
                    }.frame(maxWidth: .infinity, alignment: .leading).padding(.bottom, 12)
                }
            }.padding(.horizontal, 30).padding(.top, 54).padding(.bottom, 24)
        }
        .frame(width: 780, height: 580)
        .background(Color(nsColor: .windowBackgroundColor))
        .ignoresSafeArea()
    }

    private var appearance: some View {
        VStack(alignment: .leading, spacing: 24) {
            VStack(alignment: .leading, spacing: 0) {
                HStack {
                    Text("Text preview").font(.system(size: 11, weight: .medium)).foregroundColor(previewMuted)
                    Spacer()
                    Text("Menlo").font(.system(size: 11)).foregroundColor(previewMuted.opacity(0.8))
                }.padding(.bottom, 18)
                VStack(alignment: .leading, spacing: 8) {
                    HStack(spacing: 8) {
                        Text("❯").foregroundColor(previewGreen)
                        Text("~/Projects/lyn").foregroundColor(accent)
                    }
                    Text("cargo run --release").foregroundColor(previewText)
                    HStack(spacing: 8) {
                        Text("Finished").foregroundColor(previewGreen)
                        Text("in 0.12s").foregroundColor(previewMuted)
                    }
                }.font(.custom("Menlo", size: model.fontSize))
                    .frame(height: 115, alignment: .topLeading)
                    .accessibilityElement(children: .ignore)
                    .accessibilityLabel(L("Terminal text preview at {size} points", ["size": "\(Int(model.fontSize))"]))
            }.padding(20).frame(maxWidth: .infinity, alignment: .leading)
                .background(previewBackground)
                .clipShape(RoundedRectangle(cornerRadius: 14))
                .overlay(RoundedRectangle(cornerRadius: 14).stroke(Color.primary.opacity(dark ? 0 : 0.08)))

            HStack {
                VStack(alignment: .leading, spacing: 4) {
                    Text("Appearance").font(.system(size: 13, weight: .medium))
                    Text("System follows macOS, including automatic light and dark.")
                        .font(.system(size: 11)).foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
                Spacer()
                Picker("Appearance", selection: model.appearanceBinding()) {
                    ForEach(AppearanceChoice.allCases) { Text($0.title).tag($0) }
                }.labelsHidden().pickerStyle(.segmented).frame(width: 210)
                    .accessibilityLabel("Appearance")
            }
            Divider()

            HStack {
                VStack(alignment: .leading, spacing: 4) {
                    Text("Text size").font(.system(size: 13, weight: .medium))
                    Text("Updates every open terminal.").font(.system(size: 11)).foregroundStyle(.secondary)
                }
                Spacer()
                Text(L("{size} pt", ["size": "\(Int(model.fontSize))"])).monospacedDigit().foregroundStyle(.secondary).frame(width: 44)
                Stepper("Text size", value: model.fontBinding(), in: 10...28, step: 1)
                    .labelsHidden().accessibilityLabel("Text size").accessibilityValue(L("{size} points", ["size": "\(Int(model.fontSize))"]))
            }
            Divider()
            HStack(spacing: 18) {
                VStack(alignment: .leading, spacing: 5) {
                    Text("Command journal").font(.system(size: 13, weight: .medium))
                    Text("Keep recent commands and their output alongside your terminal.")
                        .font(.system(size: 11)).foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                Toggle("Command journal", isOn: model.historyBinding()).labelsHidden().toggleStyle(.switch)
                    .accessibilityLabel("Command journal")
                    .accessibilityHint("Show recent commands and output beside the terminal")
            }
            Divider()
            HStack(alignment: .top, spacing: 18) {
                VStack(alignment: .leading, spacing: 5) {
                    Text("Language").font(.system(size: 13, weight: .medium))
                    if model.language != launchLanguage {
                        Text("Lyn changes language when it restarts. Your shells keep running.")
                            .font(.system(size: 11)).foregroundStyle(.secondary)
                            .fixedSize(horizontal: false, vertical: true)
                    } else {
                        Button("Language & Region in System Settings…") { model.openLanguageSettings() }
                            .buttonStyle(.link).font(.system(size: 11))
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                HStack(spacing: 10) {
                    if model.language != launchLanguage && model.canRestart {
                        Button("Restart Lyn") { model.restart() }.fixedSize()
                    }
                    Picker("Language", selection: model.languageBinding()) {
                        Text("Same as macOS").tag("")
                        Divider()
                        ForEach(interfaceLanguages, id: \.code) { Text(verbatim: $0.name).tag($0.code) }
                    }.labelsHidden().frame(width: 190).accessibilityLabel("Language")
                }
            }
        }
    }

    private var terminal: some View {
        VStack(alignment: .leading, spacing: 26) {
            VStack(alignment: .leading, spacing: 12) {
                Text("Shell").font(.system(size: 13, weight: .semibold))
                Text("New tabs and panes open with this shell.")
                    .font(.system(size: 12)).foregroundStyle(.secondary)
                HStack(spacing: 10) {
                    TextField("/bin/zsh", text: $model.shellDraft).font(.system(size: 13, design: .monospaced))
                        .textFieldStyle(.roundedBorder).onSubmit { model.applyShell() }.accessibilityLabel("Shell path")
                    Button("Apply") { model.applyShell() }.disabled(model.shellDraft == model.shell)
                }
                Text("Lyn’s command journal integrates with zsh.")
                    .font(.system(size: 11)).foregroundStyle(.secondary)
            }
            Divider()
            VStack(alignment: .leading, spacing: 12) {
                HStack {
                    Text("Scrollback").font(.system(size: 13, weight: .semibold))
                    Spacer()
                    Picker("Scrollback", selection: model.scrollbackBinding()) {
                        ForEach(Array(Set([UInt64(1000), 5000, 10000, 20000, 50000, 100000, model.scrollback])).sorted(), id: \.self) { lines in
                            Text(L("{count} lines", ["count": lines.formatted()])).tag(lines)
                        }
                    }.labelsHidden().frame(width: 155).accessibilityLabel("Scrollback lines")
                }
                Text("How much output each terminal remembers. More lines use more memory.")
                    .font(.system(size: 12)).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
                Label("Applies to new tabs and panes", systemImage: "info.circle")
                    .font(.system(size: 11)).foregroundStyle(.secondary)
            }
        }
    }

    private var keyboard: some View {
        VStack(alignment: .leading, spacing: 22) {
            HStack(spacing: 18) {
                VStack(alignment: .leading, spacing: 5) {
                    Text("Use Option as Alt").font(.system(size: 13, weight: .medium))
                    Text("Send Meta shortcuts to terminal programs. Turn off to type special characters with Option.")
                        .font(.system(size: 11)).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                Toggle("Use Option as Alt", isOn: model.altBinding()).labelsHidden().toggleStyle(.switch)
                    .accessibilityLabel("Use Option as Alt")
                    .accessibilityHint("Send Meta shortcuts instead of typing Option special characters")
            }
            Divider()
            Text("Shortcuts").font(.system(size: 13, weight: .semibold))
            VStack(spacing: 13) {
                shortcut("New tab", "⌘ T")
                shortcut("Rename tab", "⌘ ⇧ R")
                shortcut("Previous / next tab", "⌘ ⇧ [ / ]")
                shortcut("Split right / below", "⌘ D / ⌘ ⇧ D")
                shortcut("Grow / shrink pane", "⌘ ⌥ + / −")
                shortcut("Move between panes", "⌘ ⌥ ← ↑ ↓ →")
                shortcut("Command palette", "⌘ P")
                shortcut("Command journal", "⌘ ⇧ H")
                shortcut("Search scrollback", "⌘ F")
                shortcut("Settings", "⌘ ,")
            }
        }
    }
    private func shortcut(_ title: String, _ keys: String) -> some View {
        HStack {
            Text(L(title)).font(.system(size: 12))
            Spacer()
            Text(keys).font(.system(size: 12)).foregroundStyle(.secondary)
        }.accessibilityElement(children: .combine)
    }
}

final class SettingsWindow: NSWindow {
    override func cancelOperation(_ sender: Any?) { performClose(sender) }
    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        if handleNativeTextEditing(event, in: self) { return true }
        if event.modifierFlags.intersection(.deviceIndependentFlagsMask) == .command {
            if event.charactersIgnoringModifiers == "w" { performClose(nil); return true }
            if event.charactersIgnoringModifiers == "," { return true }
        }
        return super.performKeyEquivalent(with: event)
    }
}

private var settingsWindow: SettingsWindow?
private let settingsModel = SettingsModel()

@_cdecl("lyn_settings_show")
public func showSettings(_ size: Double, _ lines: UInt64, _ path: UnsafePointer<CChar>?, _ history: Int32, _ alt: Int32, _ look: Int32,
                         _ callback: @escaping SaveSettings) {
    precondition(Thread.isMainThread)
    settingsModel.save = callback
    if settingsWindow?.isVisible != true {
        settingsModel.sync(size, lines, path.map { String(cString: $0) } ?? "/bin/zsh", history != 0, alt != 0, look)
    }
    if settingsWindow == nil {
        let window = SettingsWindow(contentRect: NSRect(x: 0, y: 0, width: 780, height: 580),
                                    styleMask: [.titled, .closable, .fullSizeContentView], backing: .buffered, defer: false)
        window.title = L("Lyn Settings")
        window.titleVisibility = .hidden
        window.titlebarAppearsTransparent = true
        window.isReleasedWhenClosed = false
        window.contentView = NSHostingView(rootView: SettingsView(model: settingsModel))
        window.center()
        settingsWindow = window
    }
    settingsWindow?.makeKeyAndOrderFront(nil)
}

@_cdecl("lyn_settings_sync")
public func syncSettings(_ size: Double, _ lines: UInt64, _ path: UnsafePointer<CChar>?, _ history: Int32, _ alt: Int32, _ look: Int32) {
    precondition(Thread.isMainThread)
    settingsModel.sync(size, lines, path.map { String(cString: $0) } ?? "/bin/zsh", history != 0, alt != 0, look)
}
