import { useEffect, useState } from "react"
import { Row, Section, SliderRow, SwitchRow } from "@/components/row"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { attempt, useReading } from "@/hooks"
import { api } from "@/lib/api"
import type { Device, ScrollSettings, WheelSettings } from "@/lib/types"

/** The lowest threshold the agent saves; below it the wheel frees at a touch. */
const MIN_THRESHOLD = 8
/** Firmware counts to 254, but nobody spins a wheel past this. */
const MAX_THRESHOLD = 50
const DEFAULT_THRESHOLD = 16

export function WheelTab({ device }: { device: Device }) {
  const wheel = useReading(() => api.readWheel(device.key), device.online, [
    device.key,
    device.settingsRevision,
  ])
  const { scroll, capabilities } = device
  const [thumbwheel, setThumbwheel] = useState(scroll.thumbwheelSensitivity)
  useEffect(
    () => setThumbwheel(scroll.thumbwheelSensitivity),
    [scroll.thumbwheelSensitivity]
  )

  const patch = (next: Partial<ScrollSettings>) =>
    void attempt(api.setScroll(device.key, next))
  const apply = async (next: WheelSettings) => {
    wheel.setValue(next)
    if (!(await attempt(api.setWheel(device.key, next)))) wheel.reload()
  }

  return (
    <div className="space-y-8">
      {wheel.value && (
        <WheelMode
          wheel={wheel.value}
          disabled={!device.online}
          onPreview={wheel.setValue}
          onApply={(next) => void apply(next)}
        />
      )}
      <Section title="Défilement">
        {capabilities.scroll_inversion && (
          <SwitchRow
            label="Inverser le sens"
            help="La page suit le mouvement de votre doigt, comme sur un téléphone, au lieu d’aller dans l’autre sens."
            checked={scroll.invert}
            onChange={(invert) => patch({ invert })}
          />
        )}
        {capabilities.hires_wheel && (
          <SwitchRow
            label="Haute résolution"
            help="La molette envoie plusieurs petits pas par cran. Le défilement est plus précis, mais certaines applications anciennes le gèrent mal."
            checked={scroll.highResolution ?? false}
            onChange={(highResolution) => patch({ highResolution })}
          />
        )}
        <SwitchRow
          label="Défilement fluide"
          help="Chaque cran fait glisser la page au lieu de la faire sauter."
          checked={scroll.smoothWheel}
          onChange={(smoothWheel) => patch({ smoothWheel })}
        />
        {capabilities.thumbwheel && (
          <SliderRow
            label="Molette latérale"
            help="La petite molette sous le pouce. Ce réglage fixe sa vitesse de défilement horizontal."
            value={thumbwheel}
            min={1}
            max={100}
            onChange={setThumbwheel}
            onCommit={(thumbwheelSensitivity) =>
              patch({ thumbwheelSensitivity })
            }
          />
        )}
      </Section>
    </div>
  )
}

function WheelMode({
  wheel,
  disabled,
  onPreview,
  onApply,
}: {
  wheel: WheelSettings
  disabled: boolean
  onPreview: (wheel: WheelSettings) => void
  onApply: (wheel: WheelSettings) => void
}) {
  const { ratchet, threshold, torque } = wheel
  return (
    <Section title="Molette principale">
      <Row
        label="Mode"
        help="Crantée : vous sentez chaque ligne passer. Roue libre : la molette tourne sans résistance et continue sur sa lancée."
      >
        <ToggleGroup
          type="single"
          variant="outline"
          aria-label="Mode de la molette"
          disabled={disabled}
          value={ratchet ? "ratchet" : "free"}
          onValueChange={(mode) =>
            mode && onApply({ ...wheel, ratchet: mode === "ratchet" })
          }
        >
          <ToggleGroupItem value="ratchet">Crantée</ToggleGroupItem>
          <ToggleGroupItem value="free">Roue libre</ToggleGroupItem>
        </ToggleGroup>
      </Row>
      {ratchet && (
        <SwitchRow
          label="SmartShift"
          help="La molette reste crantée pour lire ligne à ligne, puis se libère toute seule quand vous la lancez, pour traverser un long document."
          checked={threshold !== null}
          disabled={disabled}
          onChange={(on) =>
            onApply({ ...wheel, threshold: on ? DEFAULT_THRESHOLD : null })
          }
        />
      )}
      {ratchet && threshold !== null && (
        <SliderRow
          label="Seuil de déclenchement"
          help="La vitesse à partir de laquelle la molette se libère. Plus le seuil est haut, plus il faut la lancer fort."
          value={threshold}
          min={Math.min(MIN_THRESHOLD, threshold)}
          max={Math.max(MAX_THRESHOLD, threshold)}
          disabled={disabled}
          onChange={(next) => onPreview({ ...wheel, threshold: next })}
          onCommit={(next) =>
            onApply({ ...wheel, threshold: Math.max(next, MIN_THRESHOLD) })
          }
        />
      )}
      {torque !== null && (
        <SliderRow
          label="Fermeté des crans"
          value={torque}
          min={1}
          max={100}
          disabled={disabled}
          format={(value) => `${value} %`}
          onChange={(next) => onPreview({ ...wheel, torque: next })}
          onCommit={(next) => onApply({ ...wheel, torque: next })}
        />
      )}
    </Section>
  )
}
