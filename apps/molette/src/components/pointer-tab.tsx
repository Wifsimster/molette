import { Plus, X } from "lucide-react"
import { Row, Section, SliderRow } from "@/components/row"
import { Button } from "@/components/ui/button"
import { Unreadable } from "@/components/unreadable"
import { attempt, useReading } from "@/hooks"
import { api } from "@/lib/api"
import type { Device } from "@/lib/types"

const MAX_PRESETS = 6

export function PointerTab({ device }: { device: Device }) {
  const dpi = useReading(() => api.readDpi(device.key), device.online, [
    device.key,
    device.settingsRevision,
  ])
  if (!dpi.value) return <Unreadable device={device} reading={dpi} />
  const { current, min, max, step } = dpi.value
  const presets = device.dpiPresets

  const show = (next: number) => dpi.setValue({ current: next, min, max, step })
  const apply = async (next: number) => {
    show(next)
    if (!(await attempt(api.setDpi(device.key, next)))) dpi.reload()
  }
  const savePresets = (next: number[]) =>
    void attempt(
      api.setDpiPresets(
        device.key,
        [...next].sort((a, b) => a - b)
      )
    )

  return (
    <Section title="Vitesse du pointeur">
      <SliderRow
        label="Sensibilité"
        help={`Le DPI mesure la distance parcourue par le pointeur pour un même geste. Plus il est élevé, plus le pointeur va vite. 1000 convient à la plupart des écrans ; cette souris va de ${min} à ${max}.`}
        value={current}
        min={min}
        max={max}
        step={step}
        disabled={!device.online}
        onChange={show}
        onCommit={(next) => void apply(next)}
      />
      <Row
        label="Valeurs enregistrées"
        help="Gardez vos vitesses préférées. Un bouton réglé sur « Changer de DPI » passe de l’une à la suivante : une lente pour la retouche, une rapide pour le reste."
      >
        <div className="flex max-w-80 flex-wrap justify-end gap-2">
          {presets.map((preset) => (
            <span
              key={preset}
              className="flex items-center rounded-lg border border-border"
            >
              <Button
                variant="ghost"
                size="sm"
                className="rounded-r-none tabular-nums aria-pressed:bg-accent"
                aria-pressed={preset === current}
                disabled={!device.online}
                onClick={() => void apply(preset)}
              >
                {preset}
              </Button>
              <Button
                variant="ghost"
                size="icon-sm"
                className="rounded-l-none text-muted-foreground"
                aria-label={`Retirer ${preset} DPI`}
                onClick={() =>
                  savePresets(presets.filter((value) => value !== preset))
                }
              >
                <X />
              </Button>
            </span>
          ))}
          {!presets.includes(current) && presets.length < MAX_PRESETS && (
            <Button
              variant="outline"
              size="sm"
              className="tabular-nums"
              onClick={() => savePresets([...presets, current])}
            >
              <Plus />
              Ajouter {current}
            </Button>
          )}
        </div>
      </Row>
    </Section>
  )
}
