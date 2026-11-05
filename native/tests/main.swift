import Foundation

// No files or user preferences are touched: persistence is replaced by this C callback.
var shouldSave = true
var calls = 0
var capturedShell = ""
func captureSave(_ size: Double, _ lines: UInt64, _ shell: UnsafePointer<CChar>?, _ history: Int32, _ alt: Int32) -> Int32 {
    calls += 1
    capturedShell = shell.map { String(cString: $0) } ?? ""
    return shouldSave ? 1 : 0
}
let model = SettingsModel()
model.save = captureSave
model.sync(14, 23456, "/bin/zsh", false, false)
assert(calls == 0 && model.scrollback == 23456, "Opening Settings must not write or normalize a custom value")
model.shellDraft = "/does/not/exist"
model.applyShell()
assert(calls == 0 && model.shell == "/bin/zsh" && model.error != nil, "Invalid shells must not reach persistence")
model.shellDraft = "/bin"
model.applyShell()
assert(calls == 0, "Directories must not be accepted as shells")
model.shellDraft = "  /bin/sh  "
model.applyShell()
assert(calls == 1 && capturedShell == "/bin/sh" && model.shell == "/bin/sh" && model.error == nil)
model.fontBinding().wrappedValue = 18
assert(model.fontSize == 18 && calls == 2)
shouldSave = false
model.fontBinding().wrappedValue = 20
assert(model.fontSize == 18 && model.error != nil, "Failed saves must roll back the visible value")
model.historyBinding().wrappedValue = true
model.altBinding().wrappedValue = true
model.scrollbackBinding().wrappedValue = 50000
assert(!model.showHistory && !model.optionAsAlt && model.scrollback == 23456)
model.shellDraft = "/bin/zsh"
model.applyShell()
assert(model.shell == "/bin/sh" && model.error != nil, "Shell save failures must preserve the active shell")
shouldSave = true
model.altBinding().wrappedValue = true
assert(model.optionAsAlt && model.error == nil, "A successful retry clears the error")
print("Native Settings: validation, persistence, rollback, retry, and custom-value checks passed")

let palette = PaletteModel()
palette.reset([
    PaletteCommand(id: 8, title: "New tab", shortcut: "⌘T", category: "Workspace", symbol: "plus", keywords: "create session"),
    PaletteCommand(id: 3, title: "Split below", shortcut: "⌘⇧D", category: "Workspace", symbol: "square", keywords: "horizontal pane underneath"),
    PaletteCommand(id: 12, title: "Settings", shortcut: "⌘,", category: "Lyn", symbol: "gearshape", keywords: "preferences configuration")
])
var executed: [Int] = []
palette.run = { executed.append($0) }
palette.query = "  HORIZONTAL pane  "
assert(palette.results.map(\.id) == [3] && palette.selectedID == 3)
palette.execute()
assert(executed == [3], "Filtered results must dispatch original IDs, not result indices")
palette.query = "préférences"
assert(palette.results.map(\.id) == [12], "Search must handle aliases, case, and accents")
palette.query = "no such command"
palette.move(1); palette.execute()
assert(palette.selectedID == nil && executed == [3], "Empty results must not run a stale selection")
palette.query = ""
assert(palette.selectedID == 8)
palette.move(-1)
assert(palette.selectedID == 12)
palette.move(1)
assert(palette.selectedID == 8)
palette.move(1); palette.execute()
assert(executed == [3, 3])
palette.reset([]); palette.move(-1); palette.execute()
assert(palette.selectedID == nil && executed == [3, 3])
print("Native Commands: search aliases, ranking input, filtered dispatch, empty results, and navigation checks passed")


let editor = TabEditorModel(TabEditorData(id: 42, name: "API", automaticName: "project", color: -1,
    colors: [.init(id: 0, name: "Sky", rgb: [127, 183, 217]), .init(id: 1, name: "Sage", rgb: [150, 201, 173])]))
var tabAccepted: Bool?
editor.finish = { tabAccepted = $0 }
editor.focus = .name
assert(!editor.activateFocus(), "Space in the name field must remain text input")
editor.advanceFocus(backwards: true)
assert(editor.focus == .done, "Shift-Tab wraps from name to Done")
editor.advanceFocus(backwards: false)
assert(editor.focus == .name)
editor.advanceFocus(backwards: false)
assert(editor.focus == .color(-1))
editor.advanceFocus(backwards: false)
assert(editor.focus == .color(0) && editor.color == -1, "Moving focus must not change the color")
assert(editor.activateFocus() && editor.color == 0, "Space selects the focused swatch")
editor.focus = .cancel
assert(editor.activateFocus() && tabAccepted == false)
editor.focus = .done
assert(editor.activateFocus() && tabAccepted == true)
print("Native Tab Editor: focus order, wrapping, color activation, and text-input preservation passed")
