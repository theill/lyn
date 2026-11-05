import AppKit
import SwiftUI

// This library is loaded on first use. The terminal and its startup path stay in Rust.
typealias SaveSettings = @convention(c) (Double, UInt64, UnsafePointer<CChar>?, Int32, Int32) -> Int32

final class SettingsModel: ObservableObject {
    @Published var fontSize: Double = 14
    @Published var scrollback: UInt64 = 20_000
    @Published var shell = "/bin/zsh"
    @Published var shellDraft = "/bin/zsh"
    @Published var showHistory = true
    @Published var optionAsAlt = false
    @Published var error: String?
    var save: SaveSettings?

    func sync(_ size: Double, _ lines: UInt64, _ path: String, _ history: Bool, _ alt: Bool) {
        fontSize = size; scrollback = lines; shell = path; shellDraft = path
        showHistory = history; optionAsAlt = alt; error = nil
    }

    @discardableResult func commit() -> Bool {
        guard let save else { return false }
        let result = shell.withCString { save(fontSize, scrollback, $0, showHistory ? 1 : 0, optionAsAlt ? 1 : 0) }
        if result == 0 {
            error = "Couldn't save your settings. Check that Lyn can write to its Application Support folder, then try again."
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
            error = "Enter the full path to an executable shell, such as /bin/zsh."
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
    var symbol: String {
        switch self { case .appearance: return "paintpalette"; case .terminal: return "terminal"; case .keyboard: return "keyboard" }
    }
    var subtitle: String {
        switch self {
        case .appearance: return "Make room for the way you work."
        case .terminal: return "Your shell. Your history."
        case .keyboard: return "Keep your hands on the keyboard."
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
    private let accent = Color(red: 0.58, green: 0.74, blue: 0.91)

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
                                Text(section.rawValue).font(.system(size: 13, weight: selection == section ? .semibold : .regular))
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
                    Text(selection.rawValue).font(.system(size: 25, weight: .semibold))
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
                                .accessibilityLabel("Settings error: \(error)")
                        }
                    }.frame(maxWidth: .infinity, alignment: .leading).padding(.bottom, 12)
                }
                Text(selection == .terminal ? "Use Apply or Return to save a shell change." : "Changes save automatically.").font(.system(size: 11)).foregroundStyle(.tertiary)
                    .padding(.top, 14)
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
                    Text("Text preview").font(.system(size: 11, weight: .medium)).foregroundColor(Color.white.opacity(0.55))
                    Spacer()
                    Text("Menlo").font(.system(size: 11)).foregroundColor(Color.white.opacity(0.4))
                }.padding(.bottom, 18)
                VStack(alignment: .leading, spacing: 8) {
                    HStack(spacing: 8) {
                        Text("❯").foregroundColor(Color(red: 0.61, green: 0.77, blue: 0.66))
                        Text("~/Projects/lyn").foregroundColor(accent)
                    }
                    Text("cargo run --release").foregroundColor(Color(red: 0.86, green: 0.89, blue: 0.93))
                    HStack(spacing: 8) {
                        Text("Finished").foregroundColor(Color(red: 0.61, green: 0.77, blue: 0.66))
                        Text("in 0.12s").foregroundColor(.white.opacity(0.55))
                    }
                }.font(.custom("Menlo", size: model.fontSize))
                    .frame(height: 115, alignment: .topLeading)
                    .accessibilityElement(children: .ignore)
                    .accessibilityLabel("Terminal text preview at \(Int(model.fontSize)) points")
            }.padding(20).frame(maxWidth: .infinity, alignment: .leading)
                .background(Color(red: 0.09, green: 0.114, blue: 0.153))
                .clipShape(RoundedRectangle(cornerRadius: 14))

            HStack {
                VStack(alignment: .leading, spacing: 4) {
                    Text("Text size").font(.system(size: 13, weight: .medium))
                    Text("Updates every open terminal.").font(.system(size: 11)).foregroundStyle(.secondary)
                }
                Spacer()
                Text("\(Int(model.fontSize)) pt").monospacedDigit().foregroundStyle(.secondary).frame(width: 44)
                Stepper("Text size", value: model.fontBinding(), in: 10...28, step: 1)
                    .labelsHidden().accessibilityLabel("Text size").accessibilityValue("\(Int(model.fontSize)) points")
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
                            Text("\(lines.formatted()) lines").tag(lines)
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
            Text(title).font(.system(size: 12))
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
public func showSettings(_ size: Double, _ lines: UInt64, _ path: UnsafePointer<CChar>?, _ history: Int32, _ alt: Int32,
                         _ callback: @escaping @convention(c) (Double, UInt64, UnsafePointer<CChar>?, Int32, Int32) -> Int32) {
    precondition(Thread.isMainThread)
    settingsModel.save = callback
    if settingsWindow?.isVisible != true {
        settingsModel.sync(size, lines, path.map { String(cString: $0) } ?? "/bin/zsh", history != 0, alt != 0)
    }
    if settingsWindow == nil {
        let window = SettingsWindow(contentRect: NSRect(x: 0, y: 0, width: 780, height: 580),
                                    styleMask: [.titled, .closable, .fullSizeContentView], backing: .buffered, defer: false)
        window.title = "Lyn Settings"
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
public func syncSettings(_ size: Double, _ lines: UInt64, _ path: UnsafePointer<CChar>?, _ history: Int32, _ alt: Int32) {
    precondition(Thread.isMainThread)
    settingsModel.sync(size, lines, path.map { String(cString: $0) } ?? "/bin/zsh", history != 0, alt != 0)
}
