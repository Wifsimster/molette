import { useEffect, useState } from "react"
import { Row, Section, SliderRow, SwitchRow } from "@/components/row"
import { Button } from "@/components/ui/button"
import { attempt } from "@/hooks"
import { api } from "@/lib/api"
import type { Settings } from "@/lib/types"

export interface BatteryDevice {
  /** As in `Settings.lowBatteryMuted`. */
  id: string
  name: string
}

const save = (patch: Partial<Settings>) => void attempt(api.setSettings(patch))

/** When Molette reminds the user to charge a device, and which ones. */
export function BatteryAlerts({
  settings,
  devices,
}: {
  settings: Settings
  devices: BatteryDevice[]
}) {
  const saved = settings.lowBatteryThreshold
  const [threshold, setThreshold] = useState(saved)
  useEffect(() => setThreshold(saved), [saved])
  const muted = settings.lowBatteryMuted

  return (
    <Section
      title="Alertes de batterie"
      help="Un message s’affiche au premier plan, en bas à droite de l’écran, quand un appareil est à recharger. Il reste là jusqu’à ce que vous le fermiez. Molette lit les batteries toutes les 15 minutes, même fenêtre fermée."
    >
      <SwitchRow
        label="Me prévenir quand une batterie est faible"
        checked={settings.lowBatteryNotifications}
        onChange={(lowBatteryNotifications) =>
          save({ lowBatteryNotifications })
        }
      />
      {settings.lowBatteryNotifications && (
        <>
          <SliderRow
            label="Seuil d’alerte"
            value={threshold}
            min={5}
            max={50}
            step={5}
            format={(value) => `${value} %`}
            onChange={setThreshold}
            onCommit={(lowBatteryThreshold) => save({ lowBatteryThreshold })}
          />
          <SwitchRow
            label="Rappeler chaque jour"
            help="Répète l’alerte toutes les 24 heures tant que l’appareil n’est pas rechargé. Sinon, une seule alerte par décharge."
            checked={settings.lowBatteryReminder}
            onChange={(lowBatteryReminder) => save({ lowBatteryReminder })}
          />
          {devices.map(({ id, name }) => (
            <SwitchRow
              key={id}
              label={name}
              checked={!muted.includes(id)}
              onChange={(on) =>
                save({
                  lowBatteryMuted: on
                    ? muted.filter((other) => other !== id)
                    : [...muted, id],
                })
              }
            />
          ))}
          <Row
            label="Voir un exemple"
          >
            <Button
              variant="outline"
              size="sm"
              onClick={() => void attempt(api.tryBatteryAlert())}
            >
              Afficher
            </Button>
          </Row>
        </>
      )}
    </Section>
  )
}
