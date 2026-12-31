import type { Battery, BatteryAlert } from "@/lib/types"

export interface Charge {
  /** 0 to 100. */
  fill: number
  /** What the device reported; some only know a rough level. */
  percentage: number | null
  charging: boolean
}

export type Tone = "low" | "medium" | "high"

const LOW = 20
const MEDIUM = 50

/** How full to draw a battery that reports a level instead of a percentage. */
const LEVEL_FILL: Record<Battery["level"], number | null> = {
  Critical: 5,
  Low: 20,
  Good: 60,
  Full: 100,
  Unknown: null,
}

export function chargeOf({ percentage, level, status }: Battery): Charge | null {
  const fill = percentage ?? LEVEL_FILL[level]
  if (fill === null) return null
  return { fill, percentage, charging: status.startsWith("Charging") }
}

export function toneOf(fill: number): Tone {
  if (fill <= LOW) return "low"
  return fill <= MEDIUM ? "medium" : "high"
}

export function alertText({ percentage, full }: BatteryAlert): string {
  if (full) {
    return percentage === null
      ? "Batterie chargée, à débrancher"
      : `Chargé à ${percentage} %, à débrancher`
  }
  return percentage === null
    ? "Batterie faible, à recharger"
    : `Il reste ${percentage} %, à recharger`
}

export function chargeText({ fill, percentage, charging }: Charge): string {
  if (charging && percentage === null) return "En charge"
  const amount =
    percentage !== null
      ? `${percentage} %`
      : { low: "Faible", medium: "Moyenne", high: "Bonne" }[toneOf(fill)]
  return charging ? `${amount}, en charge` : amount
}
