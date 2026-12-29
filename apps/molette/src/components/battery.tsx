import { Zap } from "lucide-react"
import { chargeText, toneOf, type Charge, type Tone } from "@/lib/battery"
import { cn } from "@/lib/utils"

const FILL: Record<Tone, string> = {
  low: "bg-destructive",
  medium: "bg-warning",
  high: "bg-success",
}

/** A battery that fills and changes colour with its charge. */
export function BatteryIcon({ charge }: { charge: Charge }) {
  const text = `Batterie : ${chargeText(charge)}`
  return (
    <span
      role="img"
      aria-label={text}
      title={text}
      className="relative inline-flex shrink-0 items-center gap-px"
    >
      <span className="flex h-3 w-6 rounded-[4px] border border-foreground/40 p-px">
        <span
          style={{ width: `${charge.fill}%` }}
          className={cn(
            "min-w-0.5 rounded-[2px] transition-[width,background-color] duration-500 ease-out",
            FILL[toneOf(charge.fill)]
          )}
        />
      </span>
      <span className="h-1 w-0.5 rounded-r-full bg-foreground/40" />
      {charge.charging && (
        <Zap
          aria-hidden
          strokeWidth={5}
          className="absolute left-3 size-3.5 -translate-x-1/2 animate-in fill-foreground stroke-background [paint-order:stroke] zoom-in-50 fade-in-0"
        />
      )}
    </span>
  )
}

/** The same battery with its charge written next to it. */
export function BatteryLabel({ charge }: { charge: Charge }) {
  return (
    <span className="inline-flex items-center gap-2 tabular-nums">
      <BatteryIcon charge={charge} />
      <span aria-hidden>{chargeText(charge)}</span>
    </span>
  )
}
