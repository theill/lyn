import Foundation

// No files or user preferences are touched: persistence is replaced by this closure.
var shouldSave = true
var calls = 0
var captured = SettingsState()
let model = SettingsModel()
model.save = { json in
    calls += 1
    if let state = SettingsState.decode(json) { captured = state }
    return shouldSave
}
var opened = SettingsState()
opened.scrollback = 23456
opened.showHistory = false
model.sync(opened)
assert(calls == 0 && model.state.scrollback == 23456, "Opening Settings must not write or normalize a custom value")
model.shellDraft = "/does/not/exist"
model.applyShell()
assert(calls == 0 && model.state.shell == "/bin/zsh" && model.error != nil, "Invalid shells must not reach persistence")
model.shellDraft = "/bin"
model.applyShell()
assert(calls == 0, "Directories must not be accepted as shells")
model.shellDraft = "  /bin/sh  "
model.applyShell()
assert(calls == 1 && captured.shell == "/bin/sh" && model.state.shell == "/bin/sh" && model.error == nil)
model.binding(\.fontSize).wrappedValue = 18
assert(model.state.fontSize == 18 && calls == 2)
shouldSave = false
model.binding(\.fontSize).wrappedValue = 20
assert(model.state.fontSize == 18 && model.error != nil, "Failed saves must roll back the visible value")
model.binding(\.showHistory).wrappedValue = true
model.binding(\.optionAsAlt).wrappedValue = true
model.binding(\.scrollback).wrappedValue = 50000
model.binding(\.cursorStyle).wrappedValue = "bar"
assert(!model.state.showHistory && !model.state.optionAsAlt && model.state.scrollback == 23456 && model.state.cursorStyle == "block")
model.shellDraft = "/bin/zsh"
model.applyShell()
assert(model.state.shell == "/bin/sh" && model.error != nil, "Shell save failures must preserve the active shell")
shouldSave = true
model.binding(\.optionAsAlt).wrappedValue = true
assert(model.state.optionAsAlt && model.error == nil, "A successful retry clears the error")
model.binding(\.appearance).wrappedValue = "dark"
assert(captured.appearance == "dark", "Appearance saves with Rust's name for Dark")
let json = captured.encoded() ?? ""
assert(json.contains("\"font_size\"") && json.contains("\"cursor_style\"") && json.contains("\"last_update_check\""),
       "Settings cross with config.toml's field names")
let fromRust = SettingsState.decode(#"{"font_size":13.0,"scrollback":1000,"shell":"/bin/zsh","show_history":true,"option_as_alt":false,"appearance":"light","font_family":"","line_height":1.2,"cursor_style":"bar","cursor_blink":true,"program_cursor":false,"notify_finished":true,"notify_after":30,"notify_programs":true,"bounce_dock":false,"notification_sound":false,"last_update_check":0,"cross_check_prefix":"Compare this:"}"#)
assert(fromRust?.cursorStyle == "bar" && fromRust?.lineHeight == 1.2 && fromRust?.notifyAfter == 30 && fromRust?.bounceDock == false && fromRust?.crossCheckPrefix == "Compare this:",
       "Rust's JSON decodes into SettingsState")
assert(UpdateStatus.decode(#"{"state":"up_to_date","detail":null}"#) == .upToDate)
assert(UpdateStatus.decode(#"{"state":"available","detail":"0.5.0"}"#) == .available("0.5.0"))
assert(UpdateStatus.decode(#"{"state":"failed","detail":"Offline"}"#) == .failed("Offline"))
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

// Menu bar: Lyn's items show their shortcuts, but a key press in the terminal stays with
// Rust's key handling; a click (or a key press in another window) runs the item.
import AppKit
_ = NSApplication.shared
var menuCalls: [Int32] = []
var menuText: String?
let recordMenu: MenuCallback = { id, text in
    menuCalls.append(id)
    menuText = text.map { String(cString: $0) }
}
let menuJSON = #"""
[{"title":"Shell","items":[{"title":"New Tab","action":0,"key":"t","modifiers":["cmd"]},{"role":"separator"},
  {"title":"Hide Lyn","selector":"hide:","key":"h","modifiers":["cmd"]}]},
 {"title":"Edit","items":[{"title":"Paste","action":1,"key":"v","modifiers":["cmd"],"role":"paste"}]},
 {"title":"Window","role":"window","items":[{"title":"Focus Pane Right","action":2,"key":"right","modifiers":["cmd","alt"]}]}]
"""#
let specs = try! JSONDecoder().decode([MenuSpec].self, from: menuJSON.data(using: .utf8)!)
menuTarget.callback = recordMenu
let bar = buildMainMenu(specs)
NSApp.mainMenu = bar
func keyPress(_ chars: String, _ flags: NSEvent.ModifierFlags) -> NSEvent {
    NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: flags, timestamp: 0, windowNumber: 0,
                     context: nil, characters: chars, charactersIgnoringModifiers: chars, isARepeat: false, keyCode: 17)!
}
menuTarget.terminalIsKey = { true }
assert(!bar.performKeyEquivalent(with: keyPress("t", .command)) && menuCalls.isEmpty,
       "In the terminal, ⌘T must reach Rust's key handling instead of the menu")
menuTarget.terminalIsKey = { false }
assert(bar.performKeyEquivalent(with: keyPress("t", .command)) && menuCalls == [0],
       "With another window key, the menu runs the action")
menuTarget.terminalIsKey = { true }
let shell = bar.item(withTitle: "Shell")!.submenu!
shell.performActionForItem(at: 0)
assert(menuCalls == [0, 0], "Clicking an item runs it while the terminal is key")
let hide = shell.item(withTitle: "Hide Lyn")!
assert(hide.target == nil && hide.action == #selector(NSApplication.hide(_:)), "Native items use the responder chain")
let right = bar.item(withTitle: "Window")!.submenu!.item(at: 0)!
assert(right.keyEquivalent == String(Character(UnicodeScalar(NSRightArrowFunctionKey)!))
       && right.keyEquivalentModifierMask == [.command, .option])
assert(NSApp.windowsMenu === bar.item(withTitle: "Window")!.submenu, "The Window menu lists windows")
NSPasteboard.general.clearContents()
NSPasteboard.general.setString("pasted text", forType: .string)
bar.item(withTitle: "Edit")!.submenu!.performActionForItem(at: 0)
assert(menuCalls == [0, 0, 1] && menuText == "pasted text", "Paste hands the pasteboard text to Rust")
let popupJSON = #"""
[{"id":0,"title":"Send to Claude","symbol":"arrow.up.right"},
 {"separator":true},
 {"title":"Send Without Prefix","submenu":[{"id":1,"title":"Claude"}]},
 {"separator":true},
 {"id":2,"title":"Copy Answer","symbol":"doc.on.doc"}]
"""#
let popupSpecs = try! JSONDecoder().decode([PopupItemSpec].self, from: popupJSON.data(using: .utf8)!)
let popupTarget = PopupMenuTarget()
let popupMenu = buildPopupMenu(popupSpecs, target: popupTarget)
assert(popupMenu.items.count == 5 && popupMenu.item(at: 1)!.isSeparatorItem)
popupMenu.item(at: 2)!.submenu!.performActionForItem(at: 0)
assert(popupTarget.chosen == 1, "Popup submenu items dispatch their assigned id")
popupMenu.performActionForItem(at: 4)
assert(popupTarget.chosen == 2, "Top-level popup items dispatch their assigned id")
print("Native Menu: key routing, clicks, native items, arrows, Window menu, paste, and popup menu checks passed")
