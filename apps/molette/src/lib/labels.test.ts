import { describe, expect, it } from "vitest"
import { actionLabel, appName, errorText } from "./labels"

describe("actionLabel", () => {
  it("translates catalog actions and falls back to the core's label", () => {
    expect(actionLabel({ value: "Copy", label: "Copy" })).toBe("Copier")
    expect(actionLabel({ value: "Brand New", label: "Brand New" })).toBe(
      "Brand New"
    )
  })

  it("describes actions that carry a value", () => {
    expect(
      actionLabel({ value: { CustomShortcut: "Super+Shift+S" }, label: "" })
    ).toBe("Win + Maj + S")
    expect(actionLabel({ value: { SetDpiPreset: 0 }, label: "" })).toBe(
      "DPI enregistré 1"
    )
    expect(
      actionLabel({
        value: { OpenApplication: { path: "x", display_name: "Figma" } },
        label: "",
      })
    ).toBe("Ouvrir Figma")
  })
})

describe("appName", () => {
  it("prefers the reported name, then the executable", () => {
    const path = "c:\\program files\\app\\code.exe"
    expect(appName(path, [{ id: path, name: "Visual Studio Code" }])).toBe(
      "Visual Studio Code"
    )
    expect(appName(path, [])).toBe("Code")
  })
})

describe("errorText", () => {
  it("translates known codes and shows the detail of unknown ones", () => {
    expect(errorText({ code: "unsupported", message: "x" })).toContain(
      "ne prend pas en charge"
    )
    expect(errorText({ code: "internal", message: "détail" })).toBe("détail")
  })
})
