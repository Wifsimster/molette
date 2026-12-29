import { describe, expect, it } from "vitest"
import { inOrder, reorder } from "./order"

const items = (...slots: string[]) => slots.map((slot) => ({ slot }))

describe("sidebar order", () => {
  it("keeps the usual order until something is moved", () => {
    expect(inOrder(items("mouse", "headset"), [])).toEqual(
      items("mouse", "headset")
    )
  })

  it("puts a new device after the sorted ones", () => {
    expect(
      inOrder(items("new", "mouse", "headset"), ["headset", "mouse"])
    ).toEqual(items("headset", "mouse", "new"))
  })

  it("keeps the place of a device that is not connected", () => {
    expect(
      reorder(["mouse", "webcam", "headset"], ["headset", "mouse"])
    ).toEqual(["headset", "webcam", "mouse"])
  })

  it("adds the devices it did not know", () => {
    expect(reorder([], ["b", "a"])).toEqual(["b", "a"])
    expect(reorder(["a"], ["b", "a"])).toEqual(["b", "a"])
  })
})
