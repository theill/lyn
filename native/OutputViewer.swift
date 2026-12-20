import AppKit
import SwiftUI

struct OutputViewerData: Decodable {
    let title: String
    let command: String
    let output: String
    let emptyText: String
    let truncatedText: String?
    let copyLabel: String
    let doneLabel: String
}

final class OutputViewerModel: ObservableObject {
    let data: OutputViewerData
    @Published var copied = false
    var close: (() -> Void)?

    init(_ data: OutputViewerData) {
        self.data = data
    }

    func copyOutput() {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(data.output, forType: .string)
        copied = true
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.2) { [weak self] in
            self?.copied = false
        }
    }
}

/// Native scrollable, selectable read-only monospace text view for command output.
struct OutputTextView: NSViewRepresentable {
    let text: String

    func makeNSView(context: Context) -> NSScrollView {
        let scroll = NSScrollView()
        scroll.hasVerticalScroller = true
        scroll.hasHorizontalScroller = false
        scroll.autohidesScrollers = true
        scroll.drawsBackground = false
        scroll.borderType = .noBorder

        let textView = NSTextView()
        textView.isEditable = false
        textView.isSelectable = true
        textView.drawsBackground = false
        textView.font = NSFont.monospacedSystemFont(ofSize: 12, weight: .regular)
        textView.textColor = .labelColor
        textView.textContainerInset = NSSize(width: 12, height: 10)
        textView.isHorizontallyResizable = false
        textView.isVerticallyResizable = true
        textView.autoresizingMask = [.width]
        textView.textContainer?.widthTracksTextView = true
        textView.string = text

        scroll.documentView = textView
        return scroll
    }

    func updateNSView(_ scroll: NSScrollView, context: Context) {
        if let textView = scroll.documentView as? NSTextView, textView.string != text {
            textView.string = text
        }
    }
}

struct OutputViewerView: View {
    @ObservedObject var model: OutputViewerModel
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        let empty = model.data.output.isEmpty
        VStack(alignment: .leading, spacing: 14) {
            VStack(alignment: .leading, spacing: 8) {
                Text(verbatim: model.data.title)
                    .font(.system(size: 17, weight: .semibold))
                Text(verbatim: model.data.command)
                    .font(.system(size: 12, design: .monospaced))
                    .foregroundStyle(.secondary)
                    .lineLimit(2)
                    .truncationMode(.tail)
                    .textSelection(.enabled)
                    .padding(.horizontal, 10)
                    .padding(.vertical, 6)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(
                        Color.primary.opacity(scheme == .dark ? 0.06 : 0.04),
                        in: RoundedRectangle(cornerRadius: 8, style: .continuous)
                    )
                    .overlay(
                        RoundedRectangle(cornerRadius: 8, style: .continuous)
                            .strokeBorder(Color.primary.opacity(0.07), lineWidth: 0.5)
                    )
            }

            Group {
                if empty {
                    VStack(spacing: 8) {
                        Image(systemName: "text.alignleft")
                            .font(.system(size: 22, weight: .light))
                            .foregroundStyle(.tertiary)
                        Text(verbatim: model.data.emptyText)
                            .font(.system(size: 13))
                            .foregroundStyle(.secondary)
                    }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else {
                    OutputTextView(text: model.data.output)
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                }
            }
            .background(
                Color.primary.opacity(scheme == .dark ? 0.05 : 0.035),
                in: RoundedRectangle(cornerRadius: 10, style: .continuous)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .strokeBorder(Color.primary.opacity(0.08), lineWidth: 0.75)
            )

            HStack(spacing: 10) {
                if let truncated = model.data.truncatedText, !truncated.isEmpty {
                    Label(truncated, systemImage: "info.circle")
                        .font(.system(size: 11))
                        .foregroundStyle(.secondary)
                }
                Spacer()
                if !empty {
                    Button {
                        model.copyOutput()
                    } label: {
                        HStack(spacing: 5) {
                            if model.copied {
                                Image(systemName: "checkmark")
                                    .font(.system(size: 11, weight: .semibold))
                            }
                            Text(verbatim: model.data.copyLabel)
                        }
                    }
                }
                Button(model.data.doneLabel) { model.close?() }
                    .keyboardShortcut(.defaultAction)
                    .buttonStyle(.borderedProminent)
            }
            .controlSize(.large)
        }
        .padding(22)
        .frame(width: empty ? 480 : 640, height: empty ? 260 : 480)
        .modifier(PaletteSurface())
    }
}

final class OutputViewerPanel: NSPanel {
    var cancel: (() -> Void)?
    override var canBecomeKey: Bool { true }
    override func cancelOperation(_ sender: Any?) { cancel?() }
    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        if handleNativeTextEditing(event, in: self) { return true }
        if event.modifierFlags.intersection(.deviceIndependentFlagsMask) == .command,
           event.charactersIgnoringModifiers == "w" {
            cancel?()
            return true
        }
        return super.performKeyEquivalent(with: event)
    }
}

private var outputViewerPanel: OutputViewerPanel?

@_cdecl("lyn_output_viewer_show")
public func showOutputViewer(
    _ json: UnsafePointer<CChar>?,
    _ callback: @escaping @convention(c) () -> Void
) -> Int32 {
    precondition(Thread.isMainThread)
    guard outputViewerPanel == nil,
          let json,
          let bytes = String(cString: json).data(using: .utf8),
          let data = try? JSONDecoder().decode(OutputViewerData.self, from: bytes),
          let owner = NSApp.keyWindow ?? NSApp.mainWindow,
          owner.attachedSheet == nil else {
        return 0
    }
    let model = OutputViewerModel(data)
    let panel = OutputViewerPanel(
        contentRect: .zero,
        styleMask: [.borderless],
        backing: .buffered,
        defer: false
    )
    panel.title = data.title
    panel.isOpaque = false
    panel.backgroundColor = .clear
    panel.hasShadow = true
    panel.isReleasedWhenClosed = false

    let host = PaletteHostingView(rootView: OutputViewerView(model: model))
    panel.contentView = host
    panel.setContentSize(host.fittingSize)

    model.close = { [weak panel, weak owner] in
        guard let panel, outputViewerPanel === panel else { return }
        outputViewerPanel = nil
        owner?.endSheet(panel)
        panel.orderOut(nil)
        callback()
    }
    panel.cancel = { [weak model] in model?.close?() }
    outputViewerPanel = panel
    host.layoutSubtreeIfNeeded()
    owner.beginSheet(panel)
    panel.invalidateShadow()
    return 1
}
