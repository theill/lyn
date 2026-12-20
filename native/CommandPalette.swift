import AppKit
import SwiftUI

struct PaletteCommand: Decodable, Identifiable, Equatable {
    let id: Int
    let title: String
    let shortcut: String
    let category: String
    let symbol: String
    let keywords: String
}

final class PaletteModel: ObservableObject {
    @Published var commands: [PaletteCommand] = []
    @Published var query = "" { didSet { selectedID = results.first?.id } }
    @Published var selectedID: Int?
    var run: ((Int) -> Void)?
    var cancel: (() -> Void)?

    private func normalized(_ text: String) -> String {
        text.folding(options: [.caseInsensitive, .diacriticInsensitive], locale: .current)
    }
    var results: [PaletteCommand] {
        let search = normalized(query.trimmingCharacters(in: .whitespacesAndNewlines))
        guard !search.isEmpty else { return commands }
        let words = search.split(whereSeparator: \.isWhitespace).map(String.init)
        return commands.enumerated().compactMap { index, command -> (PaletteCommand, Int, Int)? in
            let title = normalized(command.title)
            let terms = title + " " + normalized(command.category + " " + command.keywords)
            guard words.allSatisfy({ terms.contains($0) }) else { return nil }
            let score = title == search ? 0 : title.hasPrefix(search) ? 1 : title.contains(search) ? 2 : words.allSatisfy({ title.contains($0) }) ? 3 : 4
            return (command, score, index)
        }.sorted { $0.1 == $1.1 ? $0.2 < $1.2 : $0.1 < $1.1 }.map(\.0)
    }
    func reset(_ commands: [PaletteCommand]) {
        self.commands = commands
        query = ""
        selectedID = commands.first?.id
    }
    func move(_ delta: Int) {
        let matches = results
        guard !matches.isEmpty else { selectedID = nil; return }
        let current = matches.firstIndex(where: { $0.id == selectedID }) ?? 0
        selectedID = matches[(current + delta % matches.count + matches.count) % matches.count].id
    }
    func execute() {
        guard let id = selectedID, results.contains(where: { $0.id == id }) else { return }
        run?(id)
    }
}

struct PaletteSearch: NSViewRepresentable {
    @ObservedObject var model: PaletteModel
    func makeCoordinator() -> Coordinator { Coordinator(model) }
    func makeNSView(context: Context) -> NSSearchField {
        let field = NSSearchField()
        field.placeholderString = L("Search commands…")
        field.font = .systemFont(ofSize: 18)
        (field.cell as? NSSearchFieldCell)?.searchButtonCell = nil
        field.isBordered = false
        field.drawsBackground = false
        field.focusRingType = .none
        field.sendsSearchStringImmediately = true
        field.delegate = context.coordinator
        field.setAccessibilityLabel(L("Search commands"))
        context.coordinator.field = field
        return field
    }
    func updateNSView(_ field: NSSearchField, context: Context) {
        if field.stringValue != model.query { field.stringValue = model.query }
    }
    final class Coordinator: NSObject, NSSearchFieldDelegate {
        let model: PaletteModel
        weak var field: NSSearchField?
        init(_ model: PaletteModel) { self.model = model }
        func controlTextDidChange(_ notification: Notification) {
            if let field = notification.object as? NSSearchField { model.query = field.stringValue }
        }
        func control(_ control: NSControl, textView: NSTextView, doCommandBy command: Selector) -> Bool {
            // Let the input method own navigation while composing marked text.
            if textView.hasMarkedText() { return false }
            switch command {
            case #selector(NSResponder.moveDown(_:)): model.move(1)
            case #selector(NSResponder.moveUp(_:)): model.move(-1)
            case #selector(NSResponder.insertNewline(_:)): model.execute()
            case #selector(NSResponder.cancelOperation(_:)): model.cancel?()
            default: return false
            }
            return true
        }
    }
}

struct PaletteSurface: ViewModifier {
    static var cornerRadius: CGFloat {
        if #available(macOS 26.0, *) { return 22 }
        return 18
    }

    @ViewBuilder func body(content: Content) -> some View {
        let shape = RoundedRectangle(cornerRadius: Self.cornerRadius, style: .continuous)
        if #available(macOS 26.0, *) {
            content.glassEffect(.regular, in: shape)
        } else {
            content.background(SidebarMaterial()).clipShape(shape)
        }
    }
}

// The glass shape only defines SwiftUI's material. AppKit still hosts it in a
// rectangular surface, whose backing and cached window shadow can show through
// the corners. Clip the native backing too, before the panel is ever ordered in.
final class PaletteHostingView<Content: View>: NSHostingView<Content> {
    override var isOpaque: Bool { false }

    required init(rootView: Content) {
        super.init(rootView: rootView)
        wantsLayer = true
        layer?.backgroundColor = NSColor.clear.cgColor
        layer?.cornerRadius = PaletteSurface.cornerRadius
        layer?.cornerCurve = .continuous
        layer?.masksToBounds = true
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("Use init(rootView:)") }
}

struct CommandPaletteView: View {
    @ObservedObject var model: PaletteModel
    @State private var hoveredID: Int?
    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 14) {
                Image(systemName: "magnifyingglass").font(.system(size: 19)).foregroundStyle(.secondary)
                    .accessibilityHidden(true)
                PaletteSearch(model: model).frame(height: 34)
                Button { model.cancel?() } label: {
                    Text("esc").font(.system(size: 11, weight: .medium)).foregroundStyle(.secondary)
                        .padding(.horizontal, 7).padding(.vertical, 4)
                        .background(Color.primary.opacity(0.06), in: RoundedRectangle(cornerRadius: 5, style: .continuous))
                        .overlay(RoundedRectangle(cornerRadius: 5, style: .continuous).strokeBorder(Color.primary.opacity(0.08), lineWidth: 0.5))
                }.buttonStyle(.plain).accessibilityLabel("Dismiss command palette")
            }.padding(.horizontal, 22).padding(.vertical, 18)
            Divider().padding(.horizontal, 16)
            HStack {
                Text(model.query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? L("Commands") : L("Results"))
                Spacer()
                Text("\(model.results.count)").monospacedDigit()
            }.font(.system(size: 11, weight: .medium)).foregroundStyle(.secondary)
                .padding(.horizontal, 24).padding(.top, 16).padding(.bottom, 8)
            if model.results.isEmpty {
                VStack(spacing: 12) {
                    Image(systemName: "magnifyingglass").font(.system(size: 28, weight: .light)).foregroundStyle(.secondary)
                    Text("No matching commands").font(.system(size: 15, weight: .medium))
                    Text("Try “split”, “tab”, or “settings”.").font(.system(size: 12)).foregroundStyle(.secondary)
                }.frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                ScrollViewReader { proxy in
                    ScrollView {
                        LazyVStack(spacing: 3) {
                            ForEach(model.results) { command in
                                Button {
                                    model.selectedID = command.id
                                    model.execute()
                                } label: {
                                    HStack(spacing: 13) {
                                        Image(systemName: command.symbol).font(.system(size: 17, weight: .regular))
                                            .foregroundStyle(.secondary).frame(width: 26)
                                        VStack(alignment: .leading, spacing: 3) {
                                            Text(command.title).font(.system(size: 13, weight: .medium)).foregroundStyle(.primary)
                                            Text(command.category).font(.system(size: 10)).foregroundStyle(.secondary)
                                        }
                                        Spacer(minLength: 10)
                                        Text(command.shortcut).font(.system(size: 12)).foregroundStyle(.secondary)
                                    }.padding(.horizontal, 14).padding(.vertical, 10)
                                        .frame(maxWidth: .infinity, alignment: .leading)
                                        .background(
                                            model.selectedID == command.id
                                                ? Color.primary.opacity(0.10)
                                                : hoveredID == command.id
                                                    ? Color.primary.opacity(0.045)
                                                    : Color.clear
                                        )
                                        .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
                                        .contentShape(Rectangle())
                                }.buttonStyle(.plain).id(command.id)
                                    .onHover { hovering in
                                        hoveredID = hovering ? command.id : (hoveredID == command.id ? nil : hoveredID)
                                    }
                                    .accessibilityLabel(command.title)
                                    .accessibilityHint(command.category + ", " + command.shortcut)
                                    .accessibilityAddTraits(model.selectedID == command.id ? .isSelected : [])
                            }
                        }.padding(.horizontal, 12).padding(.bottom, 10)
                    }
                    .onChange(of: model.selectedID) { id in
                        if let id { proxy.scrollTo(id) }
                    }
                }
            }
            Divider().padding(.horizontal, 16)
            HStack(spacing: 18) {
                Text("↑ ↓  Navigate")
                Text("↵  Run command")
                Spacer()
                Image(systemName: "command").accessibilityHidden(true)
            }.font(.system(size: 11)).foregroundStyle(.secondary)
                .padding(.horizontal, 24).padding(.vertical, 14)
        }
        .frame(width: 620, height: 530)
        .modifier(PaletteSurface())
    }
}

final class CommandPalettePanel: NSPanel, NSWindowDelegate {
    var completion: ((Int, Bool) -> Void)?
    override var canBecomeKey: Bool { true }
    override var canBecomeMain: Bool { false }
    override func cancelOperation(_ sender: Any?) { completion?(-1, true) }
    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        if handleNativeTextEditing(event, in: self) { return true }
        if event.modifierFlags.intersection(.deviceIndependentFlagsMask) == .command,
           ["p", "w"].contains(event.charactersIgnoringModifiers ?? "") {
            completion?(-1, true)
            return true
        }
        return super.performKeyEquivalent(with: event)
    }
    func windowDidResignKey(_ notification: Notification) { completion?(-1, false) }
}

private var commandPanel: CommandPalettePanel?
private let paletteModel = PaletteModel()
private weak var paletteOwner: NSWindow?
private var paletteCallback: (@convention(c) (Int32) -> Void)?
private var palettePresented = false

private func dismissPalette(_ command: Int, restoreFocus: Bool) {
    guard palettePresented else { return }
    palettePresented = false
    commandPanel?.orderOut(nil)
    if restoreFocus { paletteOwner?.makeKeyAndOrderFront(nil) }
    paletteCallback?(Int32(command))
}

private func findSearchField(in view: NSView) -> NSSearchField? {
    if let search = view as? NSSearchField { return search }
    for child in view.subviews { if let search = findSearchField(in: child) { return search } }
    return nil
}

@_cdecl("lyn_palette_show")
public func showCommandPalette(_ catalog: UnsafePointer<CChar>?, _ callback: @escaping @convention(c) (Int32) -> Void) {
    precondition(Thread.isMainThread)
    if palettePresented { dismissPalette(-1, restoreFocus: true); return }
    guard let catalog,
          let data = String(cString: catalog).data(using: .utf8),
          let commands = try? JSONDecoder().decode([PaletteCommand].self, from: data) else {
        callback(-2); return
    }
    paletteOwner = NSApp.keyWindow ?? NSApp.mainWindow
    paletteCallback = callback
    paletteModel.reset(commands)
    paletteModel.run = { dismissPalette($0, restoreFocus: true) }
    paletteModel.cancel = { dismissPalette(-1, restoreFocus: true) }
    if commandPanel == nil {
        let panel = CommandPalettePanel(contentRect: NSRect(x: 0, y: 0, width: 620, height: 530),
                                        styleMask: [.borderless], backing: .buffered, defer: false)
        panel.title = L("Lyn Commands")
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = true
        panel.level = .floating
        panel.hidesOnDeactivate = true
        panel.isReleasedWhenClosed = false
        panel.collectionBehavior = [.fullScreenAuxiliary]
        panel.completion = { dismissPalette($0, restoreFocus: $1) }
        panel.delegate = panel
        panel.contentView = PaletteHostingView(rootView: CommandPaletteView(model: paletteModel))
        commandPanel = panel
    }
    guard let panel = commandPanel else { callback(-2); return }
    if let owner = paletteOwner {
        let screen = owner.screen?.visibleFrame ?? owner.frame
        let x = min(max(owner.frame.midX - panel.frame.width / 2, screen.minX), screen.maxX - panel.frame.width)
        let y = min(max(owner.frame.midY - panel.frame.height / 2 + 50, screen.minY), screen.maxY - panel.frame.height)
        panel.setFrameOrigin(NSPoint(x: x, y: y))
    } else { panel.center() }
    // Build the rounded backing before the window server computes its shadow.
    panel.contentView?.layoutSubtreeIfNeeded()
    panel.contentView?.displayIfNeeded()
    palettePresented = true
    panel.makeKeyAndOrderFront(nil)
    panel.invalidateShadow()
    // Layout creates the AppKit search field before selecting it as first responder.
    panel.contentView?.layoutSubtreeIfNeeded()
    if let content = panel.contentView, let search = findSearchField(in: content) {
        panel.makeFirstResponder(search)
    } else {
        DispatchQueue.main.async {
            guard palettePresented, panel.isKeyWindow,
                  let content = panel.contentView, let search = findSearchField(in: content) else { return }
            panel.makeFirstResponder(search)
        }
    }
}


// winit owns the application menu, so native auxiliary windows cannot rely on an
// AppKit Edit menu to route standard field-editor shortcuts.
func handleNativeTextEditing(_ event: NSEvent, in window: NSWindow) -> Bool {
    guard let editor = window.firstResponder as? NSTextView else { return false }
    let modifiers = event.modifierFlags.intersection(.deviceIndependentFlagsMask)
    let key = event.charactersIgnoringModifiers?.lowercased()
    if modifiers == [.command, .shift], key == "z" {
        editor.undoManager?.redo(); return true
    }
    guard modifiers == .command else { return false }
    switch key {
    case "a": editor.selectAll(nil)
    case "c": editor.copy(nil)
    case "x": editor.cut(nil)
    case "v": editor.paste(nil)
    case "z": editor.undoManager?.undo()
    default: return false
    }
    return true
}
