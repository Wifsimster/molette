import { describe, expect, it } from "vitest"
import { meterFill } from "./audio"

describe("microphone meter", () => {
  it("is empty in silence and full at the maximum", () => {
    expect([0, 0.001, 1, 2].map(meterFill)).toEqual([0, 0, 100, 100])
  })

  it("shows a normal voice in its upper half", () => {
    expect(meterFill(0.1)).toBeCloseTo(66.7, 1)
  })
})
