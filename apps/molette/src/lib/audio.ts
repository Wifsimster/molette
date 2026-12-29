/** The quietest level the meter shows, in decibels below the maximum. */
const FLOOR_DB = -60

/** How much of the meter a peak (0 to 1) fills, in percent, as ears hear it. */
export function meterFill(peak: number): number {
  if (peak <= 0) return 0
  const fill = 1 - (20 * Math.log10(peak)) / FLOOR_DB
  return Math.min(Math.max(fill, 0), 1) * 100
}
