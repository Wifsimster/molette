import { Info } from "lucide-react"
import { useId, type ReactNode } from "react"
import { Button } from "@/components/ui/button"
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover"
import { Slider } from "@/components/ui/slider"
import { Switch } from "@/components/ui/switch"

/** A titled group of settings, separated by hairlines. */
export function Section({
  title,
  help,
  children,
}: {
  title: string
  help?: string
  children: ReactNode
}) {
  return (
    <section>
      <div className="mb-2 flex h-6 items-center gap-1">
        <h2 className="text-sm font-medium">{title}</h2>
        {help && <Help about={title}>{help}</Help>}
      </div>
      <div className="divide-y divide-border/60 border-y border-border/60">
        {children}
      </div>
    </section>
  )
}

/** Explains a notion on demand, so that the row itself stays short. */
export function Help({ about, children }: { about: string; children: ReactNode }) {
  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button
          variant="ghost"
          size="icon-xs"
          aria-label={`En savoir plus : ${about}`}
          className="text-muted-foreground"
        >
          <Info />
        </Button>
      </PopoverTrigger>
      <PopoverContent side="right" className="w-72 text-sm leading-relaxed">
        <p className="font-medium">{about}</p>
        <p className="text-muted-foreground">{children}</p>
      </PopoverContent>
    </Popover>
  )
}

export function Row({
  label,
  hint,
  help,
  htmlFor,
  children,
}: {
  label: string
  /** A short fact worth reading every time. */
  hint?: string
  /** An explanation worth reading once. */
  help?: string
  htmlFor?: string
  children?: ReactNode
}) {
  return (
    <div className="flex min-h-14 items-center justify-between gap-8 py-3">
      <div className="min-w-0">
        <div className="flex items-center gap-1">
          <label htmlFor={htmlFor} className="text-sm">
            {label}
          </label>
          {help && <Help about={label}>{help}</Help>}
        </div>
        {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
      </div>
      <div className="flex shrink-0 items-center gap-3">{children}</div>
    </div>
  )
}

export function SwitchRow({
  label,
  help,
  checked,
  disabled,
  onChange,
}: {
  label: string
  help?: string
  checked: boolean
  disabled?: boolean
  onChange: (checked: boolean) => void
}) {
  const id = useId()
  return (
    <Row label={label} help={help} htmlFor={id}>
      <Switch
        id={id}
        checked={checked}
        disabled={disabled}
        onCheckedChange={onChange}
      />
    </Row>
  )
}

/** A slider that previews while it moves and commits when released. */
export function SliderRow({
  label,
  hint,
  help,
  value,
  min,
  max,
  step = 1,
  disabled,
  format = String,
  onChange,
  onCommit,
  children,
}: {
  label: string
  hint?: string
  help?: string
  value: number
  min: number
  max: number
  step?: number
  disabled?: boolean
  format?: (value: number) => string
  onChange: (value: number) => void
  onCommit: (value: number) => void
  children?: ReactNode
}) {
  return (
    <Row label={label} hint={hint} help={help}>
      {children}
      <Slider
        aria-label={label}
        className="w-56"
        value={[value]}
        min={min}
        max={max}
        step={step}
        disabled={disabled}
        onValueChange={([next]) => next !== undefined && onChange(next)}
        onValueCommit={([next]) => next !== undefined && onCommit(next)}
      />
      <output className="w-14 text-right text-sm text-muted-foreground tabular-nums">
        {format(value)}
      </output>
    </Row>
  )
}
