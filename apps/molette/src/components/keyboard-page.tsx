import { BatteryLabel } from "@/components/battery"
import { KeyboardRender } from "@/components/keyboard-render"
import { PageHeader } from "@/components/page-header"
import { Row, Section, SliderRow } from "@/components/row"
import { Unreadable } from "@/components/unreadable"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { attempt, useReading } from "@/hooks"
import { api } from "@/lib/api"
import type { Keyboard, KeyboardChange, KeyboardSettings, Rgb } from "@/lib/types"

const OFF = 0
const EFFECTS: [number, string][] = [
  [OFF, "Éteint"],
  [1, "Fixe"],
  [2, "Respiration"],
  [3, "Arc-en-ciel"],
  [4, "Éclair"],
  [5, "Gouttes de pluie"],
  [7, "Ondulations"],
  [8, "Étoiles"],
  [10, "Serpent"],
  [11, "Néon"],
  [12, "Réaction aux touches"],
  [13, "Vague"],
  [15, "Moulin"],
  [16, "Cascade"],
  [17, "Floraison"],
]
const BRIGHTNESS_MAX = 9
const SPEED_MAX = 4

const SLEEP_SECONDS = [60, 120, 300, 600, 1200]

const RAINBOW: Rgb[] = [
  [255, 70, 70],
  [255, 190, 60],
  [90, 220, 110],
  [70, 200, 240],
  [110, 110, 255],
  [220, 90, 230],
]

/** What the drawing shows: one chosen colour, or all of them. */
function lightOf(settings: KeyboardSettings | null): {
  colors: Rgb[]
  intensity: number
} {
  const { effect, brightness, color, palette } = settings ?? { effect: OFF }
  const single = color != null && palette ? palette[color] : undefined
  return {
    colors: single ? [single] : RAINBOW,
    intensity:
      effect === OFF ? 0 : (brightness ?? BRIGHTNESS_MAX) / BRIGHTNESS_MAX,
  }
}

export function KeyboardPage({ keyboard }: { keyboard: Keyboard }) {
  const { id, name, online, battery } = keyboard
  const settings = useReading(() => api.readKeyboard(id), online, [id])
  const { value } = settings

  const show = (change: KeyboardChange) =>
    value && settings.setValue({ ...value, ...change })
  const write = async (change: KeyboardChange) => {
    show(change)
    const done = await attempt(api.updateKeyboard(id, change))
    // Each effect keeps its own options.
    if (!done || change.effect !== undefined) settings.reload()
  }

  return (
    <div className="max-w-2xl">
      <PageHeader
        title={name}
        detail={
          <>
            {online ? "Récepteur 2,4 GHz" : "En veille"}
            <BatteryLabel charge={{ ...battery, fill: battery.percentage ?? 100 }} />
          </>
        }
      />
      <div className="space-y-8 pt-6">
        <KeyboardRender name={name} {...lightOf(online ? value : null)} />
        {!online ? (
          <p className="text-sm text-muted-foreground">
            Appuyez sur une touche pour réveiller le clavier et lire ses
            réglages.
          </p>
        ) : value ? (
          <Settings value={value} onPreview={show} onWrite={write} />
        ) : (
          <Unreadable device={keyboard} reading={settings} />
        )}
      </div>
    </div>
  )
}

function Settings({
  value,
  onPreview,
  onWrite,
}: {
  value: KeyboardSettings
  onPreview: (change: KeyboardChange) => void
  onWrite: (change: KeyboardChange) => void
}) {
  const { effect, brightness, speed, color, palette, sleepSeconds } = value
  const effects = EFFECTS.some(([id]) => id === effect)
    ? EFFECTS
    : [...EFFECTS, [effect, "Réglé sur le clavier"] as const]
  const delays = [...new Set([...SLEEP_SECONDS, sleepSeconds])].sort(
    (a, b) => a - b
  )

  return (
    <>
      <Section
        title="Éclairage"
        help="Ces réglages sont enregistrés dans le clavier : ils restent actifs quand Molette est fermée, et sur un autre ordinateur."
      >
        <Row label="Effet">
          <Select
            value={String(effect)}
            onValueChange={(next) => onWrite({ effect: Number(next) })}
          >
            <SelectTrigger aria-label="Effet" className="w-56">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {effects.map(([id, label]) => (
                <SelectItem key={id} value={String(id)}>
                  {label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </Row>
        {color !== null && (
          <Row label="Couleur">
            <Colors
              palette={palette}
              color={color}
              onChange={(next) => onWrite({ color: next })}
            />
          </Row>
        )}
        {brightness !== null && (
          <SliderRow
            label="Luminosité"
            value={brightness}
            min={0}
            max={BRIGHTNESS_MAX}
            format={(level) => `${Math.round((level / BRIGHTNESS_MAX) * 100)} %`}
            onChange={(next) => onPreview({ brightness: next })}
            onCommit={(next) => onWrite({ brightness: next })}
          />
        )}
        {speed !== null && (
          <SliderRow
            label="Vitesse"
            value={speed}
            min={0}
            max={SPEED_MAX}
            format={(level) => String(level + 1)}
            onChange={(next) => onPreview({ speed: next })}
            onCommit={(next) => onWrite({ speed: next })}
          />
        )}
      </Section>
      <Section title="Énergie">
        <Row
          label="Mise en veille"
          help="Sans frappe pendant ce délai, le clavier s’éteint pour économiser sa batterie. La première touche le réveille."
        >
          <Select
            value={String(sleepSeconds)}
            onValueChange={(next) => onWrite({ sleepSeconds: Number(next) })}
          >
            <SelectTrigger aria-label="Mise en veille" className="w-56">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {delays.map((seconds) => (
                <SelectItem key={seconds} value={String(seconds)}>
                  {sleepLabel(seconds)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </Row>
      </Section>
    </>
  )
}

function sleepLabel(seconds: number): string {
  if (seconds % 60 !== 0) return `Après ${seconds} secondes`
  return seconds === 60 ? "Après 1 minute" : `Après ${seconds / 60} minutes`
}

function Colors({
  palette,
  color,
  onChange,
}: {
  palette: Rgb[]
  color: number
  onChange: (color: number) => void
}) {
  const swatches = [
    ...palette.map((rgb, index) => ({
      name: `Couleur ${index + 1}`,
      background: `rgb(${rgb.join(" ")})`,
    })),
    {
      name: "Multicolore",
      background: `conic-gradient(${[...RAINBOW, RAINBOW[0]]
        .map((rgb) => `rgb(${rgb?.join(" ")})`)
        .join(", ")})`,
    },
  ]
  return (
    <ToggleGroup
      type="single"
      aria-label="Couleur"
      spacing={1}
      value={String(color)}
      onValueChange={(next) => next && onChange(Number(next))}
    >
      {swatches.map(({ name, background }, index) => (
        <ToggleGroupItem
          key={name}
          value={String(index)}
          aria-label={name}
          title={name}
          className="group/swatch size-7 min-w-0 rounded-full p-0"
        >
          <span
            style={{ background }}
            className="size-4 rounded-full ring-1 ring-foreground/20 transition-[scale] ring-inset group-data-[state=on]/swatch:scale-125"
          />
        </ToggleGroupItem>
      ))}
    </ToggleGroup>
  )
}
