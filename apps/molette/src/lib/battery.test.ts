import { describe, expect, it } from "vitest"
import { chargeOf, chargeText, toneOf } from "./battery"

describe("battery", () => {
  it("changes tone at 20 and 50 %", () => {
    expect([0, 20, 21, 50, 51, 100].map(toneOf)).toEqual([
      "low",
      "low",
      "medium",
      "medium",
      "high",
      "high",
    ])
  })

  it("draws a rough level when the device gives no percentage", () => {
    const low = chargeOf({ percentage: null, level: "Low", status: "Discharging" })
    expect(low && toneOf(low.fill)).toBe("low")
    expect(low && chargeText(low)).toBe("Faible")
    expect(
      chargeOf({ percentage: null, level: "Unknown", status: "Unknown" })
    ).toBeNull()
  })

  it("says when it is charging, even slowly", () => {
    const charge = chargeOf({ percentage: 40, level: "Good", status: "ChargingSlow" })
    expect(charge && chargeText(charge)).toBe("40 %, en charge")
    expect(chargeText({ fill: 100, percentage: null, charging: true })).toBe(
      "En charge"
    )
  })
})
