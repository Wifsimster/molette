import { cn } from "@/lib/utils"

/** Ridges of a scroll wheel seen from the front: x, y, width, height, opacity. */
const RIDGES = [
  [357, 183, 310, 45, 0.55],
  [317, 264, 390, 119, 0.88],
  [302, 439, 420, 147, 1.00],
  [317, 642, 390, 119, 0.88],
  [357, 795, 310, 45, 0.55],
] as const

/** The mark of `src-tauri/icon.svg` without its plate. */
export function Logo({
  rolling,
  className,
}: {
  /** Lights the ridges one after the other, as if the wheel turned. */
  rolling?: boolean
  className?: string
}) {
  return (
    <svg
      viewBox="162 162 700 700"
      aria-hidden
      className={cn("fill-current", className)}
    >
      {RIDGES.map(([x, y, width, height, opacity], index) => (
        <rect
          key={y}
          x={x}
          y={y}
          width={width}
          height={height}
          rx={height / 2}
          opacity={opacity}
          className={rolling ? "animate-ridge" : undefined}
          style={{ animationDelay: `${index * 120}ms` }}
        />
      ))}
    </svg>
  )
}
