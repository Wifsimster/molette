import { AudioSection, useAudio } from "@/components/audio-section"
import { BatteryLabel } from "@/components/battery"
import { OpenEarRender } from "@/components/bluetooth-render"
import { PageHeader } from "@/components/page-header"
import { Row, Section, SliderRow } from "@/components/row"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Unreadable } from "@/components/unreadable"
import { attempt, useReading } from "@/hooks"
import { api } from "@/lib/api"
import type { Headset, HeadsetSettings } from "@/lib/types"

const SLEEP_MINUTES = [0, 5, 10, 15, 30, 60]

function sleepLabel(minutes: number): string {
  if (minutes === 0) return "Jamais"
  return minutes === 60 ? "Après 1 heure" : `Après ${minutes} minutes`
}

export function HeadsetPage({ headset }: { headset: Headset }) {
  const { battery, bluetooth, online } = headset
  const settings = useReading(() => api.readHeadset(headset.id), online, [
    headset.id,
  ])
  const { value } = settings
  const audio = useAudio(headset.name)

  const show = (change: Partial<HeadsetSettings>) =>
    value && settings.setValue({ ...value, ...change })
  const write = async (
    change: Partial<HeadsetSettings>,
    work: Promise<void>
  ) => {
    show(change)
    if (!(await attempt(work))) settings.reload()
  }
  const detail = online ? (
    <>
      {bluetooth ? "Bluetooth" : "Récepteur Lightspeed"}
      {battery && (
        <BatteryLabel charge={{ ...battery, fill: battery.percentage }} />
      )}
    </>
  ) : bluetooth ? (
    "Déconnecté"
  ) : (
    "Éteint"
  )

  return (
    <div className="max-w-3xl">
      <PageHeader title={headset.name} detail={detail} />
      <div className="grid grid-cols-[14rem_minmax(0,1fr)] items-start gap-10 pt-6">
        <Render headset={headset} />
        {!online ? (
          <p className="text-sm text-muted-foreground">
            {bluetooth
              ? "Allumez le casque et connectez-le à ce PC pour régler le son."
              : "Allumez le casque pour lire ses réglages."}
          </p>
        ) : value ? (
          <div className="space-y-8">
            <AudioSection title="Écoute" flow="output" audio={audio} />
            <AudioSection title="Micro" flow="input" audio={audio}>
              {value.sidetone !== null && (
                <SliderRow
                  label="Retour micro"
                  help="Fait entendre votre propre voix dans le casque. Utile pour ne pas parler trop fort quand les coussinets isolent bien."
                  value={value.sidetone}
                  min={0}
                  max={100}
                  format={(level) => `${level} %`}
                  onChange={(sidetone) => show({ sidetone })}
                  onCommit={(sidetone) =>
                    void write(
                      { sidetone },
                      api.setHeadsetSidetone(headset.id, sidetone)
                    )
                  }
                />
              )}
            </AudioSection>
            {value.sleepMinutes !== null && (
              <Section title="Batterie">
                <SleepRow
                  minutes={value.sleepMinutes}
                  onChange={(sleepMinutes) =>
                    void write(
                      { sleepMinutes },
                      api.setHeadsetSleep(headset.id, sleepMinutes)
                    )
                  }
                />
              </Section>
            )}
          </div>
        ) : (
          <Unreadable
            device={{ name: headset.name, online }}
            reading={settings}
          />
        )}
      </div>
    </div>
  )
}

/** The headset over a soft light, without which black on black disappears. */
function Render({ headset }: { headset: Headset }) {
  const { bluetooth, model } = headset
  const image = useReading(
    async () =>
      (await (bluetooth
        ? api.namedRender(headset.name)
        : api.modelRender(model))) ?? "",
    true,
    [model]
  )
  return (
    <div className="flex min-h-72 items-center justify-center bg-radial from-foreground/20 to-transparent to-70%">
      {bluetooth && image.value === "" && <OpenEarRender name={headset.name} />}
      {image.value && (
        <img
          src={image.value}
          alt={headset.name}
          draggable={false}
          className="max-h-72 animate-in duration-300 select-none fade-in-0"
        />
      )}
    </div>
  )
}

function SleepRow({
  minutes,
  onChange,
}: {
  minutes: number
  onChange: (minutes: number) => void
}) {
  const choices = [...new Set([...SLEEP_MINUTES, minutes])].sort(
    (a, b) => a - b
  )
  return (
    <Row
      label="Extinction automatique"
      help="Le casque s’éteint seul après ce délai sans être utilisé, pour économiser sa batterie."
    >
      <Select
        value={String(minutes)}
        onValueChange={(next) => onChange(Number(next))}
      >
        <SelectTrigger aria-label="Extinction automatique" className="w-56">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {choices.map((choice) => (
            <SelectItem key={choice} value={String(choice)}>
              {sleepLabel(choice)}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </Row>
  )
}
