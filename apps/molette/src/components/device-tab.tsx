import { useState } from "react"
import { Row, Section, SwitchRow } from "@/components/row"
import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { attempt, useReading } from "@/hooks"
import { api } from "@/lib/api"
import type { Device, HostSlot } from "@/lib/types"

const channel = (slot: HostSlot) => `Canal ${slot.index + 1}`

export function DeviceTab({ device }: { device: Device }) {
  const hosts = useReading(
    () => api.readHosts(device.key),
    device.online && device.capabilities.easy_switch,
    [device.key]
  )
  const [target, setTarget] = useState<HostSlot | null>(null)

  const rename = (input: string) => {
    const name = input.trim() || device.modelName
    if (name !== device.name)
      void attempt(
        api.setName(device.key, name === device.modelName ? "" : name)
      )
  }

  return (
    <div className="space-y-8">
      <Section title="Général">
        <Row label="Nom" htmlFor="device-name">
          <Input
            id="device-name"
            key={device.name}
            defaultValue={device.name}
            placeholder={device.modelName}
            className="w-64"
            onBlur={(event) => rename(event.target.value)}
            onKeyDown={(event) =>
              event.key === "Enter" && event.currentTarget.blur()
            }
          />
        </Row>
        <SwitchRow
          label="Personnaliser cet appareil"
          help="Quand c’est désactivé, vos réglages sont mis de côté et l’appareil retrouve son comportement d’usine. Rien n’est effacé."
          checked={device.enabled}
          onChange={(enabled) =>
            void attempt(api.setEnabled(device.key, enabled))
          }
        />
      </Section>

      {hosts.value && (
        <Section
          title="Easy-Switch"
          help="Votre appareil peut être associé à trois ordinateurs. « Basculer » l’envoie vers un autre : il quitte alors celui-ci, jusqu’à ce que vous reveniez avec le bouton situé dessous."
        >
          {hosts.value.slots.map((slot) => (
            <Row
              key={slot.index}
              label={(slot.paired && slot.name) || channel(slot)}
              hint={
                !slot.paired ? "Libre" : slot.name ? channel(slot) : undefined
              }
            >
              {slot.index === hosts.value?.current ? (
                <span className="text-sm text-muted-foreground">
                  Cet ordinateur
                </span>
              ) : (
                slot.paired && (
                  <Button
                    variant="outline"
                    size="sm"
                    onClick={() => setTarget(slot)}
                  >
                    Basculer
                  </Button>
                )
              )}
            </Row>
          ))}
        </Section>
      )}

      <Dialog
        open={target !== null}
        onOpenChange={(open) => !open && setTarget(null)}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>
              Basculer vers {target && (target.name || channel(target))} ?
            </DialogTitle>
            <DialogDescription>
              {device.name} quittera cet ordinateur. Pour revenir, utilisez le
              bouton Easy-Switch sous l’appareil.
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <DialogClose asChild>
              <Button variant="outline">Rester ici</Button>
            </DialogClose>
            <Button
              onClick={() => {
                if (target)
                  void attempt(api.switchHost(device.key, target.index))
                setTarget(null)
              }}
            >
              Basculer
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  )
}
