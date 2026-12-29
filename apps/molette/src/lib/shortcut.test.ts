import { describe, expect, it } from "vitest"
import { heldModifiers, recordShortcut, shortcutAction } from "./shortcut"

const press = (key: string, code: string, mods: Partial<KeyboardEvent> = {}) =>
  recordShortcut({
    key,
    code,
    ctrlKey: false,
    shiftKey: false,
    altKey: false,
    metaKey: false,
    ...mods,
  })

describe("recordShortcut", () => {
  it("records modifiers on their own", () => {
    expect(
      press("Shift", "ShiftLeft", { ctrlKey: true, shiftKey: true })
    ).toEqual({ modifiers: ["Ctrl", "Shift"], key: null })
  })

  it("writes modifiers in the agent's order", () => {
    expect(
      press("T", "KeyT", { ctrlKey: true, shiftKey: true, metaKey: true })
    ).toEqual({ modifiers: ["Super", "Ctrl", "Shift"], key: "T" })
  })

  it("follows the layout for letters: AZERTY A sits on KeyQ", () => {
    expect(press("a", "KeyQ", { ctrlKey: true })).toEqual({ modifiers: ["Ctrl"], key: "A" })
  })

  it("follows the physical key for digits: AZERTY 1 types &", () => {
    expect(press("&", "Digit1", { ctrlKey: true })).toEqual({ modifiers: ["Ctrl"], key: "1" })
  })

  it("names arrows and function keys", () => {
    expect(press("ArrowLeft", "ArrowLeft", { altKey: true })).toEqual({ modifiers: ["Alt"], key: "Left" })
    expect(press("F13", "F13")).toEqual({ modifiers: [], key: "F13" })
  })

  it("records symbols, also when Shift changes the character", () => {
    const shift = { ctrlKey: true, shiftKey: true }
    expect(press("`", "Backquote", { ctrlKey: true })).toEqual({ modifiers: ["Ctrl"], key: "`" })
    expect(press("~", "Backquote", shift)).toEqual({ modifiers: ["Ctrl", "Shift"], key: "`" })
    expect(press("?", "Slash", shift)).toEqual({ modifiers: ["Ctrl", "Shift"], key: "/" })
  })

  it("does not guess a symbol another layout moved", () => {
    expect(press("?", "KeyM", { shiftKey: true })).toBeNull()
  })

  it("refuses characters the agent cannot send", () => {
    expect(press("ù", "Quote")).toBeNull()
  })
})

describe("shortcutAction", () => {
  const ctrlA = { modifiers: ["Ctrl"], key: "A" }

  it("taps or holds a full chord", () => {
    expect(shortcutAction(ctrlA, false)).toEqual({ CustomShortcut: "Ctrl+A" })
    expect(shortcutAction(ctrlA, true)).toEqual({ HoldShortcut: "Ctrl+A" })
  })

  it("holds modifiers on their own, and recognises them again", () => {
    const combo = "Ctrl+Shift+F20"
    expect(
      shortcutAction({ modifiers: ["Ctrl", "Shift"], key: null }, false)
    ).toEqual({ TapKeyHoldingModifiers: combo })
    expect(heldModifiers(combo)).toBe("Ctrl+Shift")
    expect(heldModifiers("Alt+Tab")).toBeNull()
  })
})
