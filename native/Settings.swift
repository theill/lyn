import AppKit
import Combine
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
// Settings cross as JSON with config.toml's field names (src/settings.rs); Rust saves them and
// answers 1 when it did. A button that needs Rust (Restart Lyn, Check for Updates) calls `act`.
public typealias SaveSettings = @convention(c) (UnsafePointer<CChar>) -> Int32
public typealias SettingsAction = @convention(c) (Int32) -> Void

/// Lyn's settings as config.toml holds them (src/settings.rs).
struct SettingsState: Codable, Equatable {
    var fontSize: Double = 14
    var scrollback: UInt64 = 20_000
    var shell = "/bin/zsh"
    var showHistory = true
    var optionAsAlt = false
    var appearance = "system"
    var fontFamily = ""
    var lineHeight: Double = 1
    var cursorStyle = "block"
    var cursorBlink = false
    var programCursor = true
    var notifyFinished = true
    var notifyAfter: UInt64 = 10
    var notifyPrograms = true
    var bounceDock = true
    var notificationSound = true
    var lastUpdateCheck: UInt64 = 0

    static func decode(_ json: String) -> SettingsState? {
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        return try? decoder.decode(SettingsState.self, from: Data(json.utf8))
    }
    func encoded() -> String? {
        let encoder = JSONEncoder()
        encoder.keyEncodingStrategy = .convertToSnakeCase
        return (try? encoder.encode(self)).flatMap { String(data: $0, encoding: .utf8) }
    }
}

enum AppearanceChoice: String, CaseIterable, Identifiable {
    case system, light, dark
    var id: String { rawValue }
    var title: String {
        switch self { case .system: return L("System"); case .light: return L("Light"); case .dark: return L("Dark") }
    }
}

enum CursorChoice: String, CaseIterable, Identifiable {
    case block, bar, underline
    var id: String { rawValue }
    var title: String {
        switch self { case .block: return L("Block"); case .bar: return L("Bar"); case .underline: return L("Underline") }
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

/// Monospaced font families Lyn can load: those in the folders src/theme.rs searches, plus SF Mono,
/// which ships inside Terminal.
let terminalFonts: [String] = {
    let folders = [NSHomeDirectory() + "/Library/Fonts", "/Library/Fonts", "/System/Library/Fonts"]
    var families = Set<String>()
    for family in NSFontManager.shared.availableFontFamilies {
        guard let member = NSFontManager.shared.availableMembers(ofFontFamily: family)?.first,
              let name = member.first as? String, let font = NSFont(name: name, size: 12), font.isFixedPitch,
              let url = CTFontDescriptorCopyAttribute(font.fontDescriptor, kCTFontURLAttribute) as? URL,
              folders.contains(where: { url.path.hasPrefix($0) }) else { continue }
        families.insert(family)
    }
    if FileManager.default.fileExists(atPath: "/System/Applications/Utilities/Terminal.app/Contents/Resources/Fonts") {
        families.insert("SF Mono")
    }
    families.remove("Menlo")
    return families.sorted { $0.localizedCaseInsensitiveCompare($1) == .orderedAscending }
}()

final class SettingsModel: ObservableObject {
    @Published var state = SettingsState()
    @Published var shellDraft = "/bin/zsh"
    @Published var error: String?
    @Published var language = launchLanguage
    /// Hands Rust the settings as JSON; true when they were saved.
    var save: ((String) -> Bool)?
    var act: ((Int32) -> Void)?

    func sync(_ next: SettingsState) {
        state = next
        shellDraft = next.shell
        error = nil
    }

    /// Saves `next`; on failure the window keeps showing what is actually saved.
    @discardableResult func commit(_ next: SettingsState) -> Bool {
        guard let save, let json = next.encoded() else { return false }
        if save(json) {
            state = next
            error = nil
            return true
        }
        error = L("Couldn't save your settings. Check that Lyn can write to its Application Support folder, then try again.")
        return false
    }

    func binding<Value>(_ path: WritableKeyPath<SettingsState, Value>) -> Binding<Value> {
        Binding(get: { self.state[keyPath: path] }, set: { value in
            var next = self.state
            next[keyPath: path] = value
            self.commit(next)
        })
    }

    func applyShell() {
        let path = shellDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        var directory: ObjCBool = false
        guard path.hasPrefix("/"), FileManager.default.fileExists(atPath: path, isDirectory: &directory),
              !directory.boolValue, FileManager.default.isExecutableFile(atPath: path) else {
            error = L("Enter the full path to an executable shell, such as /bin/zsh.")
            return
        }
        var next = state
        next.shell = path
        if commit(next) { shellDraft = path }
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
    var canRestart: Bool { act != nil && Bundle.main.bundleURL.pathExtension == "app" }
    func restart() { act?(1) }
    func checkForUpdates() { act?(2) }

    func open(_ address: String) {
        if let url = URL(string: address) { NSWorkspace.shared.open(url) }
    }
    func openLanguageSettings() {
        // macOS 13 and later; older systems open the Language & Region pane.
        if #available(macOS 13.0, *) {
            open("x-apple.systempreferences:com.apple.Localization-Settings.extension")
        } else {
            NSWorkspace.shared.open(URL(fileURLWithPath: "/System/Library/PreferencePanes/Localization.prefPane"))
        }
    }
    func openNotificationSettings() {
        open("x-apple.systempreferences:com.apple.Notifications-Settings.extension?id=dk.lyn.terminal")
    }
    func openIconsFolder() {
        let folder = URL(fileURLWithPath: NSHomeDirectory()).appendingPathComponent("Library/Application Support/Lyn/icons")
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        NSWorkspace.shared.open(folder)
    }

    /// "Version 0.4.2 (7)" from the bundle.
    var version: String {
        let short = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? ""
        let build = Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? ""
        let number = build.isEmpty ? short : "\(short) (\(build))"
        return L("Version {version}", ["version": number])
    }
    var lastChecked: String {
        guard state.lastUpdateCheck > 0 else { return L("Never checked for updates") }
        let date = Date(timeIntervalSince1970: TimeInterval(state.lastUpdateCheck))
        let formatter = RelativeDateTimeFormatter()
        formatter.unitsStyle = .full
        return L("Last checked {when}", ["when": formatter.localizedString(for: date, relativeTo: Date())])
    }
}

/// The sections of the Settings window, each with a tile in one of Lyn's six tab colors.
enum SettingsSection: String, CaseIterable, Identifiable {
    case general, appearance, terminal, notifications, keyboard
    var id: String { rawValue }
    var title: String {
        switch self {
        case .general: return L("General")
        case .appearance: return L("Appearance")
        case .terminal: return L("Terminal")
        case .notifications: return L("Notifications")
        case .keyboard: return L("Keyboard")
        }
    }
    var subtitle: String {
        switch self {
        case .general: return L("About Lyn, updates and language.")
        case .appearance: return L("Make room for the way you work.")
        case .terminal: return L("Your shell. Your history.")
        case .notifications: return L("Hear about it when a pane needs you.")
        case .keyboard: return L("Keep your hands on the keyboard.")
        }
    }
    var symbol: String {
        switch self {
        case .general: return "gearshape.fill"
        case .appearance: return "paintpalette.fill"
        case .terminal: return "terminal.fill"
        case .notifications: return "bell.badge.fill"
        case .keyboard: return "keyboard.fill"
        }
    }
    /// Slate, Lavender, Sage, Rose and Sky from src/tab_style.rs, a shade deeper for white symbols.
    var tint: Color {
        switch self {
        case .general: return Color(red: 0.45, green: 0.53, blue: 0.65)
        case .appearance: return Color(red: 0.55, green: 0.47, blue: 0.78)
        case .terminal: return Color(red: 0.36, green: 0.62, blue: 0.47)
        case .notifications: return Color(red: 0.80, green: 0.45, blue: 0.51)
        case .keyboard: return Color(red: 0.33, green: 0.58, blue: 0.76)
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

/// A rounded tile with a white symbol, the way Lyn marks a section.
struct SectionTile: View {
    let symbol: String
    let tint: Color
    var size: CGFloat = 22
    var body: some View {
        RoundedRectangle(cornerRadius: size * 0.27, style: .continuous)
            .fill(LinearGradient(colors: [tint.opacity(0.92), tint], startPoint: .top, endPoint: .bottom))
            .frame(width: size, height: size)
            .overlay(Image(systemName: symbol).font(.system(size: size * 0.52, weight: .semibold)).foregroundColor(.white))
            .overlay(RoundedRectangle(cornerRadius: size * 0.27, style: .continuous).stroke(Color.black.opacity(0.08)))
    }
}

/// A heading and a rounded card of rows, with hairlines between them.
struct SettingsGroup<Content: View>: View {
    let title: String?
    var footer: String?
    @ViewBuilder let content: Content
    @Environment(\.colorScheme) private var scheme
    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            if let title {
                Text(title).font(.system(size: 13, weight: .semibold)).padding(.leading, 4)
            }
            VStack(spacing: 0) { content }
                .background(Color.primary.opacity(scheme == .dark ? 0.06 : 0.035))
                .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).stroke(Color.primary.opacity(0.06)))
            if let footer {
                Text(footer).font(.system(size: 11)).foregroundStyle(.secondary)
                    .fixedSize(horizontal: false, vertical: true).padding(.horizontal, 4)
            }
        }
    }
}

/// One line of a group: a title, an optional caption under it, and its control on the right.
struct SettingsRow<Control: View>: View {
    let title: String
    var caption: String?
    var divider = true
    @ViewBuilder let control: Control
    var body: some View {
        VStack(spacing: 0) {
            HStack(alignment: .center, spacing: 16) {
                VStack(alignment: .leading, spacing: 3) {
                    Text(title).font(.system(size: 13))
                    if let caption {
                        Text(caption).font(.system(size: 11)).foregroundStyle(.secondary)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }.frame(maxWidth: .infinity, alignment: .leading)
                control
            }
            .padding(.horizontal, 14).padding(.vertical, 10).frame(minHeight: 44)
            if divider { Divider().padding(.leading, 14) }
        }
    }
}

/// A keyboard shortcut drawn as small key caps.
struct KeyCaps: View {
    let keys: [String]
    var body: some View {
        HStack(spacing: 3) {
            ForEach(Array(keys.enumerated()), id: \.offset) { _, key in
                if key == "/" {
                    Text("/").font(.system(size: 11)).foregroundStyle(.secondary).padding(.horizontal, 2)
                } else {
                    Text(key).font(.system(size: 11, weight: .medium)).frame(minWidth: 20, minHeight: 20)
                        .padding(.horizontal, 3)
                        .background(RoundedRectangle(cornerRadius: 5).fill(Color.primary.opacity(0.07)))
                        .overlay(RoundedRectangle(cornerRadius: 5).stroke(Color.primary.opacity(0.10)))
                }
            }
        }.accessibilityElement(children: .combine)
    }
}

struct SettingsView: View {
    @ObservedObject var model: SettingsModel
    @State private var selection = SettingsSection.general
    @Environment(\.colorScheme) private var scheme
    // The previews use the terminal's own palette (src/theme.rs).
    private var dark: Bool { scheme == .dark }
    private var accent: Color { dark ? Color(red: 0.58, green: 0.74, blue: 0.91) : Color(red: 0.16, green: 0.41, blue: 0.67) }
    private var previewGreen: Color { dark ? Color(red: 0.61, green: 0.77, blue: 0.66) : Color(red: 0.16, green: 0.48, blue: 0.30) }
    private var previewText: Color { dark ? Color(red: 0.86, green: 0.89, blue: 0.93) : Color(red: 0.13, green: 0.16, blue: 0.20) }
    private var previewMuted: Color { dark ? Color(red: 0.56, green: 0.63, blue: 0.71) : Color(red: 0.38, green: 0.44, blue: 0.51) }
    private var previewBackground: Color { dark ? Color(red: 0.09, green: 0.114, blue: 0.153) : Color(red: 0.976, green: 0.98, blue: 0.984) }

    var body: some View {
        HStack(spacing: 0) {
            sidebar
            VStack(alignment: .leading, spacing: 0) {
                VStack(alignment: .leading, spacing: 4) {
                    Text(selection.title).font(.system(size: 22, weight: .semibold))
                    Text(selection.subtitle).font(.system(size: 13)).foregroundStyle(.secondary)
                }.padding(.horizontal, 30).padding(.bottom, 18)
                ScrollView {
                    VStack(alignment: .leading, spacing: 22) {
                        switch selection {
                        case .general: general
                        case .appearance: appearance
                        case .terminal: terminal
                        case .notifications: notifications
                        case .keyboard: keyboard
                        }
                        if let error = model.error {
                            Label(error, systemImage: "exclamationmark.circle")
                                .font(.system(size: 12)).foregroundColor(.red)
                                .fixedSize(horizontal: false, vertical: true)
                                .accessibilityLabel(L("Settings error: {error}", ["error": error]))
                        }
                    }.frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 30).padding(.bottom, 24)
                }
            }.padding(.top, 50)
        }
        .frame(width: 820, height: 640)
        .background(Color(nsColor: .windowBackgroundColor))
        .ignoresSafeArea()
    }

    private var sidebar: some View {
        VStack(alignment: .leading, spacing: 20) {
            HStack(spacing: 10) {
                appIcon(size: 36)
                VStack(alignment: .leading, spacing: 1) {
                    Text("Lyn").font(.system(size: 16, weight: .semibold))
                    Text("Settings").font(.system(size: 12)).foregroundStyle(.secondary)
                }
            }.padding(.horizontal, 10).padding(.top, 10)
            VStack(spacing: 3) {
                ForEach(SettingsSection.allCases) { section in
                    Button { selection = section } label: {
                        HStack(spacing: 10) {
                            SectionTile(symbol: section.symbol, tint: section.tint)
                            Text(section.title).font(.system(size: 13, weight: selection == section ? .semibold : .regular))
                                .foregroundColor(.primary)
                            Spacer(minLength: 0)
                        }
                        .padding(.horizontal, 8).padding(.vertical, 7)
                        .background(selection == section ? Color.primary.opacity(0.09) : Color.clear)
                        .clipShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
                        .contentShape(Rectangle())
                    }.buttonStyle(.plain).accessibilityAddTraits(selection == section ? .isSelected : [])
                }
            }
            Spacer()
            Text(verbatim: model.version).font(.system(size: 11)).foregroundStyle(.tertiary).padding(10)
        }
        .padding(10).frame(width: 210).modifier(GlassSidebar())
        .padding(.leading, 12).padding(.top, 42).padding(.bottom, 12)
    }

    @ViewBuilder private func appIcon(size: CGFloat) -> some View {
        if let path = Bundle.main.path(forResource: "Lyn", ofType: "icns"), let icon = NSImage(contentsOfFile: path) {
            Image(nsImage: icon).resizable().frame(width: size, height: size)
        } else {
            SectionTile(symbol: "bolt.fill", tint: Color(red: 0.12, green: 0.16, blue: 0.24), size: size * 0.8)
        }
    }

    // MARK: General

    private var general: some View {
        VStack(alignment: .leading, spacing: 22) {
            SettingsGroup(title: nil, footer: L("Lyn only contacts GitHub when you check for updates.")) {
                HStack(spacing: 14) {
                    appIcon(size: 52)
                    VStack(alignment: .leading, spacing: 3) {
                        Text("Lyn").font(.system(size: 15, weight: .semibold))
                        Text(verbatim: model.version).font(.system(size: 12)).foregroundStyle(.secondary)
                        Text(verbatim: model.lastChecked).font(.system(size: 11)).foregroundStyle(.tertiary)
                    }
                    Spacer()
                    Button("Check for Updates") { model.checkForUpdates() }.disabled(model.act == nil)
                }.padding(14)
            }
            SettingsGroup(title: nil) {
                SettingsRow(title: L("Language"),
                            caption: model.language != launchLanguage ? L("Lyn changes language when it restarts. Your shells keep running.") : nil,
                            divider: model.language == launchLanguage) {
                    HStack(spacing: 10) {
                        if model.language != launchLanguage && model.canRestart {
                            Button("Restart Lyn") { model.restart() }.fixedSize()
                        }
                        Picker("Language", selection: model.languageBinding()) {
                            Text("Same as macOS").tag("")
                            Divider()
                            ForEach(interfaceLanguages, id: \.code) { Text(verbatim: $0.name).tag($0.code) }
                        }.labelsHidden().frame(width: 180).accessibilityLabel("Language")
                    }
                }
                if model.language == launchLanguage {
                    HStack {
                        Button("Language & Region in System Settings…") { model.openLanguageSettings() }
                            .buttonStyle(.link).font(.system(size: 12))
                        Spacer()
                    }.padding(.horizontal, 14).padding(.vertical, 10)
                }
            }
            SettingsGroup(title: L("Program icons")) {
                SettingsRow(title: L("Your own icons"),
                            caption: L("Drop a PNG named after a program, such as htop.png, into this folder. It shows after Lyn restarts."),
                            divider: false) {
                    Button("Open Folder") { model.openIconsFolder() }
                }
            }
        }
    }

    // MARK: Appearance

    private var appearance: some View {
        VStack(alignment: .leading, spacing: 22) {
            preview(lines: true)
            SettingsGroup(title: L("Light and dark"), footer: L("System follows macOS, including automatic light and dark.")) {
                HStack(spacing: 14) {
                    ForEach(AppearanceChoice.allCases) { choice in
                        appearanceTile(choice)
                    }
                }.padding(14)
            }
            SettingsGroup(title: L("Text")) {
                SettingsRow(title: L("Font")) {
                    Picker("Font", selection: model.binding(\.fontFamily)) {
                        Text("Menlo").tag("")
                        Divider()
                        ForEach(terminalFonts, id: \.self) { Text(verbatim: $0).tag($0) }
                        if !model.state.fontFamily.isEmpty && !terminalFonts.contains(model.state.fontFamily) {
                            Text(verbatim: model.state.fontFamily).tag(model.state.fontFamily)
                        }
                    }.labelsHidden().frame(width: 200).accessibilityLabel("Font")
                }
                SettingsRow(title: L("Text size"), caption: L("Updates every open terminal.")) {
                    HStack(spacing: 8) {
                        Text(L("{size} pt", ["size": "\(Int(model.state.fontSize))"])).monospacedDigit().foregroundStyle(.secondary)
                        Stepper("Text size", value: model.binding(\.fontSize), in: 10...28, step: 1)
                            .labelsHidden().accessibilityLabel("Text size")
                            .accessibilityValue(L("{size} points", ["size": "\(Int(model.state.fontSize))"]))
                    }
                }
                SettingsRow(title: L("Line height"), caption: L("More room between lines."), divider: false) {
                    HStack(spacing: 8) {
                        Text(verbatim: "\(Int((model.state.lineHeight * 100).rounded())) %").monospacedDigit().foregroundStyle(.secondary)
                        Stepper("Line height", value: model.binding(\.lineHeight), in: 1...2, step: 0.05)
                            .labelsHidden().accessibilityLabel("Line height")
                    }
                }
            }
        }
    }

    /// A pane as Lyn draws it, with the chosen font, size, line height and cursor.
    private func preview(lines: Bool) -> some View {
        let family = model.state.fontFamily.isEmpty ? "Menlo" : model.state.fontFamily
        let font = Font.custom(family, size: model.state.fontSize)
        let spacing = max(0, (model.state.lineHeight - 1) * model.state.fontSize * 1.2)
        return VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 7) {
                RoundedRectangle(cornerRadius: 4, style: .continuous).fill(Color(red: 0.12, green: 0.16, blue: 0.24))
                    .frame(width: 22, height: 15)
                    .overlay(Text(verbatim: ">_").font(.system(size: 8, weight: .bold, design: .monospaced)).foregroundColor(.white))
                Text(verbatim: "zsh").font(.system(size: 12, weight: .medium)).foregroundColor(previewText)
                Text(verbatim: "~/Projects/lyn").font(.system(size: 12)).foregroundColor(previewMuted)
                Spacer()
                Text(verbatim: family).font(.system(size: 11)).foregroundColor(previewMuted.opacity(0.8))
            }.padding(.horizontal, 14).padding(.vertical, 10)
            VStack(alignment: .leading, spacing: spacing) {
                if lines {
                    HStack(spacing: 8) {
                        Text(verbatim: "~/Projects/lyn").foregroundColor(accent)
                        Text(verbatim: "❯").foregroundColor(previewGreen)
                        Text(verbatim: "cargo run --release").foregroundColor(previewText)
                    }
                    HStack(spacing: 8) {
                        Text(verbatim: "Finished").foregroundColor(previewGreen)
                        Text(verbatim: "in 0.12s").foregroundColor(previewMuted)
                    }
                }
                HStack(spacing: 8) {
                    Text(verbatim: "~/Projects/lyn").foregroundColor(accent)
                    Text(verbatim: "❯").foregroundColor(previewGreen)
                    CursorSample(style: CursorChoice(rawValue: model.state.cursorStyle) ?? .block,
                                 blink: model.state.cursorBlink, color: accent, size: model.state.fontSize)
                }
            }.font(font).padding(.horizontal, 16).padding(.top, 4).padding(.bottom, 16)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(previewBackground)
        .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
        .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).stroke(Color.primary.opacity(dark ? 0.08 : 0.10)))
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(L("Terminal text preview at {size} points", ["size": "\(Int(model.state.fontSize))"]))
    }

    /// A small window drawn in the colors of `choice`, with two pane cards; System is split.
    private func appearanceTile(_ choice: AppearanceChoice) -> some View {
        let selected = model.state.appearance == choice.rawValue
        return Button {
            model.binding(\.appearance).wrappedValue = choice.rawValue
        } label: {
            VStack(spacing: 7) {
                ZStack {
                    switch choice {
                    case .light: miniWindow(dark: false)
                    case .dark: miniWindow(dark: true)
                    case .system:
                        miniWindow(dark: false)
                        miniWindow(dark: true).mask(HStack(spacing: 0) { Color.clear; Color.black })
                    }
                }
                .frame(height: 70)
                .clipShape(RoundedRectangle(cornerRadius: 9, style: .continuous))
                .overlay(RoundedRectangle(cornerRadius: 9, style: .continuous)
                    .stroke(selected ? Color.accentColor : Color.primary.opacity(0.12), lineWidth: selected ? 2.5 : 1))
                Text(choice.title).font(.system(size: 12, weight: selected ? .semibold : .regular))
                    .foregroundColor(selected ? .primary : .secondary)
            }.contentShape(Rectangle())
        }.buttonStyle(.plain).frame(maxWidth: .infinity)
            .accessibilityLabel(choice.title).accessibilityAddTraits(selected ? .isSelected : [])
    }

    private func miniWindow(dark: Bool) -> some View {
        let back = dark ? Color(red: 0.12, green: 0.14, blue: 0.18) : Color(red: 0.90, green: 0.92, blue: 0.95)
        let card = dark ? Color(red: 0.09, green: 0.114, blue: 0.153) : Color(red: 0.99, green: 0.99, blue: 1.0)
        let line = dark ? Color.white.opacity(0.25) : Color.black.opacity(0.18)
        return ZStack(alignment: .topLeading) {
            back
            HStack(spacing: 3) {
                ForEach(0..<2) { index in
                    VStack(alignment: .leading, spacing: 3) {
                        RoundedRectangle(cornerRadius: 1).fill(line).frame(width: index == 0 ? 22 : 16, height: 3)
                        RoundedRectangle(cornerRadius: 1).fill(line.opacity(0.7)).frame(width: index == 0 ? 30 : 24, height: 3)
                        RoundedRectangle(cornerRadius: 1).fill(line.opacity(0.7)).frame(width: 18, height: 3)
                        Spacer(minLength: 0)
                    }.padding(5).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                        .background(RoundedRectangle(cornerRadius: 4, style: .continuous).fill(card))
                }
            }.padding(.horizontal, 6).padding(.bottom, 6).padding(.top, 14)
            HStack(spacing: 3) {
                Circle().fill(Color(red: 0.98, green: 0.37, blue: 0.34)).frame(width: 5, height: 5)
                Circle().fill(Color(red: 0.99, green: 0.74, blue: 0.18)).frame(width: 5, height: 5)
                Circle().fill(Color(red: 0.16, green: 0.79, blue: 0.25)).frame(width: 5, height: 5)
            }.padding(5)
        }
    }

    // MARK: Terminal

    private var terminal: some View {
        VStack(alignment: .leading, spacing: 22) {
            SettingsGroup(title: L("Shell"), footer: L("Lyn’s command journal integrates with zsh.")) {
                SettingsRow(title: L("New tabs and panes open with this shell."), divider: false) { EmptyView() }
                HStack(spacing: 10) {
                    TextField("/bin/zsh", text: $model.shellDraft).font(.system(size: 13, design: .monospaced))
                        .textFieldStyle(.roundedBorder).onSubmit { model.applyShell() }.accessibilityLabel("Shell path")
                    Button("Apply") { model.applyShell() }.disabled(model.shellDraft == model.state.shell)
                }.padding(.horizontal, 14).padding(.bottom, 12)
            }
            SettingsGroup(title: L("Cursor")) {
                SettingsRow(title: L("Style")) {
                    Picker("Style", selection: model.binding(\.cursorStyle)) {
                        ForEach(CursorChoice.allCases) { Text($0.title).tag($0.rawValue) }
                    }.labelsHidden().pickerStyle(.segmented).frame(width: 240).accessibilityLabel("Cursor style")
                }
                SettingsRow(title: L("Blink")) {
                    Toggle("Blink", isOn: model.binding(\.cursorBlink)).labelsHidden().toggleStyle(.switch)
                }
                SettingsRow(title: L("Programs can change the cursor"),
                            caption: L("vim and other programs switch the cursor's shape and blinking as you work."),
                            divider: false) {
                    Toggle("Programs can change the cursor", isOn: model.binding(\.programCursor)).labelsHidden().toggleStyle(.switch)
                }
            }
            SettingsGroup(title: L("History")) {
                SettingsRow(title: L("Scrollback"), caption: L("How much output each terminal remembers. Applies to new tabs and panes.")) {
                    Picker("Scrollback", selection: model.binding(\.scrollback)) {
                        ForEach(Array(Set([UInt64(1000), 5000, 10000, 20000, 50000, 100000, model.state.scrollback])).sorted(), id: \.self) { lines in
                            Text(L("{count} lines", ["count": lines.formatted()])).tag(lines)
                        }
                    }.labelsHidden().frame(width: 150).accessibilityLabel("Scrollback lines")
                }
                SettingsRow(title: L("Command journal"), caption: L("Keep recent commands and their output alongside your terminal."), divider: false) {
                    Toggle("Command journal", isOn: model.binding(\.showHistory)).labelsHidden().toggleStyle(.switch)
                        .accessibilityHint("Show recent commands and output beside the terminal")
                }
            }
        }
    }

    // MARK: Notifications

    private var notifications: some View {
        VStack(alignment: .leading, spacing: 22) {
            SettingsGroup(title: L("Commands")) {
                SettingsRow(title: L("When a long command finishes"),
                            caption: L("A notification when a command finishes in a pane you aren't looking at.")) {
                    Toggle("When a long command finishes", isOn: model.binding(\.notifyFinished)).labelsHidden().toggleStyle(.switch)
                }
                SettingsRow(title: L("Long means at least"), divider: false) {
                    Picker("Long means at least", selection: model.binding(\.notifyAfter)) {
                        ForEach(Array(Set([UInt64(5), 10, 30, 60, 300, model.state.notifyAfter])).sorted(), id: \.self) { seconds in
                            Text(duration(seconds)).tag(seconds)
                        }
                    }.labelsHidden().frame(width: 150).disabled(!model.state.notifyFinished)
                }
            }
            SettingsGroup(title: L("Programs")) {
                SettingsRow(title: L("Notifications from programs"),
                            caption: L("Claude Code and other programs can ask for your attention."), divider: false) {
                    Toggle("Notifications from programs", isOn: model.binding(\.notifyPrograms)).labelsHidden().toggleStyle(.switch)
                }
            }
            SettingsGroup(title: L("Getting your attention"), footer: L("A pane that needs you always gets a dot on its tab.")) {
                SettingsRow(title: L("Bounce the Dock icon"), caption: L("Once, while Lyn is in the background.")) {
                    Toggle("Bounce the Dock icon", isOn: model.binding(\.bounceDock)).labelsHidden().toggleStyle(.switch)
                }
                SettingsRow(title: L("Play a sound")) {
                    Toggle("Play a sound", isOn: model.binding(\.notificationSound)).labelsHidden().toggleStyle(.switch)
                }
                HStack {
                    Button("Notifications in System Settings…") { model.openNotificationSettings() }
                        .buttonStyle(.link).font(.system(size: 12))
                    Spacer()
                }.padding(.horizontal, 14).padding(.vertical, 10)
            }
        }
    }

    private func duration(_ seconds: UInt64) -> String {
        let formatter = DateComponentsFormatter()
        formatter.unitsStyle = .full
        formatter.allowedUnits = seconds < 60 ? [.second] : [.minute, .second]
        return formatter.string(from: TimeInterval(seconds)) ?? "\(seconds) s"
    }

    // MARK: Keyboard

    private var keyboard: some View {
        VStack(alignment: .leading, spacing: 22) {
            SettingsGroup(title: L("Keys")) {
                SettingsRow(title: L("Use Option as Alt"),
                            caption: L("Send Meta shortcuts to terminal programs. Turn off to type special characters with Option."),
                            divider: false) {
                    Toggle("Use Option as Alt", isOn: model.binding(\.optionAsAlt)).labelsHidden().toggleStyle(.switch)
                        .accessibilityHint("Send Meta shortcuts instead of typing Option special characters")
                }
            }
            SettingsGroup(title: L("Shortcuts")) {
                shortcut("New tab", ["⌘", "T"])
                shortcut("Rename tab", ["⌘", "⇧", "R"])
                shortcut("Previous / next tab", ["⌘", "⇧", "[", "/", "]"])
                shortcut("Split right / below", ["⌘", "D", "/", "⌘", "⇧", "D"])
                shortcut("Grow / shrink pane", ["⌘", "⌥", "+", "/", "−"])
                shortcut("Move between panes", ["⌘", "⌥", "←↑↓→"])
                shortcut("Command palette", ["⌘", "P"])
                shortcut("Command journal", ["⌘", "⇧", "H"])
                shortcut("Search scrollback", ["⌘", "F"])
                shortcut("Settings", ["⌘", ","], divider: false)
            }
        }
    }
    private func shortcut(_ title: String, _ keys: [String], divider: Bool = true) -> some View {
        SettingsRow(title: L(title), divider: divider) { KeyCaps(keys: keys) }
    }
}

/// The cursor as the terminal draws it, blinking when asked.
struct CursorSample: View {
    let style: CursorChoice
    let blink: Bool
    let color: Color
    let size: Double
    @State private var lit = true
    private let timer = Timer.publish(every: 0.53, on: .main, in: .common).autoconnect()
    var body: some View {
        let width = size * 0.6, height = size * 1.2
        ZStack(alignment: .bottomLeading) {
            Color.clear.frame(width: width, height: height)
            switch style {
            case .block: RoundedRectangle(cornerRadius: 1).fill(color.opacity(0.45)).frame(width: width, height: height)
            case .bar: Rectangle().fill(color).frame(width: 2, height: height)
            case .underline: Rectangle().fill(color).frame(width: width, height: 2)
            }
        }
        .opacity(!blink || lit ? 1 : 0)
        .onReceive(timer) { _ in lit = blink ? !lit : true }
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
public func showSettings(_ json: UnsafePointer<CChar>, _ save: @escaping SaveSettings, _ act: @escaping SettingsAction) {
    precondition(Thread.isMainThread)
    settingsModel.save = { text in text.withCString { save($0) } != 0 }
    settingsModel.act = { act($0) }
    if settingsWindow?.isVisible != true, let state = SettingsState.decode(String(cString: json)) {
        settingsModel.sync(state)
    }
    if settingsWindow == nil {
        let window = SettingsWindow(contentRect: NSRect(x: 0, y: 0, width: 820, height: 640),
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
public func syncSettings(_ json: UnsafePointer<CChar>) {
    precondition(Thread.isMainThread)
    if let state = SettingsState.decode(String(cString: json)) { settingsModel.sync(state) }
}
