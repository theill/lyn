import AppKit
import SwiftUI

struct TabEditorData: Decodable {
    struct Swatch: Decodable, Identifiable {
        let id: Int
        let name: String
        let rgb: [Double]
        var color: Color { Color(red: rgb[0] / 255, green: rgb[1] / 255, blue: rgb[2] / 255) }
    }
    let id: UInt64
    let name: String
    let automaticName: String
    let color: Int
    let colors: [Swatch]
}

enum TabEditorFocus: Hashable {
    case name, color(Int), cancel, done
}

final class TabEditorModel: ObservableObject {
    let data: TabEditorData
    @Published var name: String
    @Published var color: Int
    @Published var focus: TabEditorFocus?
    var finish: ((Bool) -> Void)?
    var focusOrder: [TabEditorFocus] {
        [.name, .color(-1)] + data.colors.map { .color($0.id) } + [.cancel, .done]
    }
    func activateFocus() -> Bool {
        switch focus {
        case .color(let id): color = id
        case .cancel: finish?(false)
        case .done: finish?(true)
        default: return false
        }
        return true
    }
    func advanceFocus(backwards: Bool) {
        let order = focusOrder
        let current = focus.flatMap { order.firstIndex(of: $0) } ?? 0
        focus = order[(current + (backwards ? -1 : 1) + order.count) % order.count]
    }
    init(_ data: TabEditorData) {
        self.data = data
        name = data.name
        color = data.color
    }
}

struct TabEditorView: View {
    @ObservedObject var model: TabEditorModel
    @FocusState private var focused: TabEditorFocus?
    var body: some View {
        VStack(alignment: .leading, spacing: 20) {
            Text("Tab appearance").font(.system(size: 17, weight: .semibold))
            VStack(alignment: .leading, spacing: 8) {
                Text("Name").font(.system(size: 12, weight: .medium)).foregroundStyle(.secondary)
                TextField(model.data.automaticName, text: $model.name)
                    .textFieldStyle(.plain).font(.system(size: 14))
                    .padding(.horizontal, 11).padding(.vertical, 9)
                    .background(
                        Color.primary.opacity(0.06),
                        in: RoundedRectangle(cornerRadius: 8, style: .continuous)
                    )
                    .overlay(
                        RoundedRectangle(cornerRadius: 8, style: .continuous)
                            .strokeBorder(
                                focused == .name ? Color.accentColor.opacity(0.75) : Color.primary.opacity(0.10),
                                lineWidth: focused == .name ? 1.5 : 0.75
                            )
                    )
                    .focused($focused, equals: .name)
                    .onSubmit { model.finish?(true) }
                    .accessibilityLabel("Tab name")
                Text("Leave empty to follow the current folder.")
                    .font(.system(size: 11)).foregroundStyle(.secondary)
            }
            VStack(alignment: .leading, spacing: 9) {
                Text("Tab color").font(.system(size: 12, weight: .medium)).foregroundStyle(.secondary)
                HStack(spacing: 12) {
                    swatch(-1, L("None"), nil)
                    ForEach(model.data.colors) { swatch($0.id, L($0.name), $0.color) }
                }
            }
            HStack(spacing: 10) {
                Spacer()
                Button("Cancel") { model.finish?(false) }.keyboardShortcut(.cancelAction)
                    .focusable().focused($focused, equals: .cancel)
                Button("Done") { model.finish?(true) }.keyboardShortcut(.defaultAction)
                    .buttonStyle(.borderedProminent)
                    .focusable().focused($focused, equals: .done)
            }.controlSize(.large)
        }
        .padding(24).frame(width: 420)
        .modifier(PaletteSurface())
        .onChange(of: model.focus) { focused = $0 }
        .onChange(of: focused) { if let focus = $0 { model.focus = focus } }
    }
    private func swatch(_ id: Int, _ name: String, _ color: Color?) -> some View {
        Button { model.color = id } label: {
            ZStack {
                Circle().fill(color ?? Color.primary.opacity(0.08)).frame(width: 24, height: 24)
                if color == nil {
                    Image(systemName: "slash.circle").font(.system(size: 24, weight: .light)).foregroundStyle(.secondary)
                }
                if model.color == id {
                    Circle().strokeBorder(Color.primary.opacity(0.7), lineWidth: 1.5).frame(width: 32, height: 32)
                    if color != nil {
                        Image(systemName: "checkmark").font(.system(size: 11, weight: .bold))
                            .foregroundStyle(Color(red: 0.12, green: 0.15, blue: 0.19))
                    }
                }
            }.frame(width: 34, height: 34).contentShape(Circle())
        }.buttonStyle(.plain)
            .focusable().focused($focused, equals: .color(id))
            .overlay(Circle().strokeBorder(focused == .color(id) ? Color.accentColor : Color.clear, lineWidth: 2)
                .frame(width: 38, height: 38).allowsHitTesting(false))
            .help(name).accessibilityLabel(name)
            .accessibilityAddTraits(model.color == id ? .isSelected : [])
    }
}

final class TabEditorPanel: NSPanel {
    var cancel: (() -> Void)?
    var advanceFocus: ((Bool) -> Void)?
    var activateFocus: (() -> Bool)?
    // Explicit traversal also works when macOS Keyboard Navigation is disabled.
    override func sendEvent(_ event: NSEvent) {
        let modifiers = event.modifierFlags.intersection([.command, .control, .option, .shift])
        if event.type == .keyDown, event.keyCode == 48,
           modifiers.isEmpty || modifiers == .shift,
           (firstResponder as? NSTextView)?.hasMarkedText() != true {
            advanceFocus?(modifiers == .shift)
            return
        }
        if event.type == .keyDown, event.keyCode == 49, modifiers.isEmpty,
           activateFocus?() == true { return }
        super.sendEvent(event)
    }
    override var canBecomeKey: Bool { true }
    override func cancelOperation(_ sender: Any?) { cancel?() }
    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        if handleNativeTextEditing(event, in: self) { return true }
        if event.modifierFlags.intersection(.deviceIndependentFlagsMask) == .command,
           event.charactersIgnoringModifiers == "w" {
            cancel?(); return true
        }
        return super.performKeyEquivalent(with: event)
    }
}

private var tabEditorPanel: TabEditorPanel?

@_cdecl("lyn_tab_editor_show")
public func showTabEditor(_ json: UnsafePointer<CChar>?, _ callback: @escaping @convention(c) (UInt64, UnsafePointer<CChar>?, Int32) -> Void) {
    precondition(Thread.isMainThread)
    guard tabEditorPanel == nil,
          let json, let bytes = String(cString: json).data(using: .utf8),
          let data = try? JSONDecoder().decode(TabEditorData.self, from: bytes),
          data.colors.allSatisfy({ $0.rgb.count == 3 }),
          let owner = NSApp.keyWindow ?? NSApp.mainWindow,
          owner.attachedSheet == nil else {
        callback(0, nil, -1); return
    }
    let model = TabEditorModel(data)
    let panel = TabEditorPanel(contentRect: .zero, styleMask: [.borderless], backing: .buffered, defer: false)
    panel.title = L("Tab appearance")
    panel.isOpaque = false
    panel.backgroundColor = .clear
    panel.hasShadow = true
    panel.isReleasedWhenClosed = false
    let host = PaletteHostingView(rootView: TabEditorView(model: model))
    panel.contentView = host
    panel.setContentSize(host.fittingSize)
    model.finish = { [weak panel, weak owner, weak model] accepted in
        guard let panel, let model, tabEditorPanel === panel else { return }
        tabEditorPanel = nil
        owner?.endSheet(panel)
        panel.orderOut(nil)
        if accepted {
            model.name.withCString { callback(data.id, $0, Int32(model.color)) }
        } else { callback(data.id, nil, -1) }
    }
    panel.cancel = { [weak model] in model?.finish?(false) }
    panel.advanceFocus = { [weak model] in model?.advanceFocus(backwards: $0) }
    panel.activateFocus = { [weak model] in model?.activateFocus() ?? false }
    tabEditorPanel = panel
    host.layoutSubtreeIfNeeded()
    owner.beginSheet(panel)
    panel.invalidateShadow()
    // onAppear can run while the hosting view is being measured, before the
    // sheet has a key window. Request focus only after beginSheet returns.
    DispatchQueue.main.async { [weak panel, weak model] in
        guard let panel, tabEditorPanel === panel else { return }
        model?.focus = .name
    }
}
