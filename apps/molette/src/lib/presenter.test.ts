import { expect, test } from "vitest"
import { appChoices, programName } from "./presenter"

const recent = [
  { id: "c:\\office16\\powerpnt.exe", name: "POWERPNT" },
  { id: "c:\\sumatra\\sumatrapdf.exe", name: "SumatraPDF" },
]

test("offers PowerPoint before it was ever opened, and only once", () => {
  expect(appChoices([], []).map((app) => app.id)).toEqual(["exe:powerpnt.exe"])
  expect(appChoices([], recent)).toEqual([
    { id: "exe:powerpnt.exe", name: "PowerPoint" },
    { id: "exe:sumatrapdf.exe", name: "SumatraPDF" },
  ])
})

test("leaves out what is already chosen", () => {
  expect(appChoices(["exe:powerpnt.exe"], recent).map((app) => app.id)).toEqual(
    ["exe:sumatrapdf.exe"]
  )
})

test("names a chosen application, even one that was never opened", () => {
  expect(programName("exe:powerpnt.exe", [])).toBe("PowerPoint")
  expect(programName("exe:sumatrapdf.exe", recent)).toBe("SumatraPDF")
  expect(programName("exe:acrobat.exe", [])).toBe("Acrobat")
})
