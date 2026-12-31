import { AudioSection, useAudio } from "@/components/audio-section"
import { BatteryLabel } from "@/components/battery"
import { ClipMicrophoneRender } from "@/components/bluetooth-render"
import { PageHeader } from "@/components/page-header"
import { useReading } from "@/hooks"
import { api } from "@/lib/api"
import type { Microphone } from "@/lib/types"

export function MicrophonePage({ microphone }: { microphone: Microphone }) {
  const { battery, bluetooth, online } = microphone
  const audio = useAudio(microphone.name)
  const detail = !bluetooth ? (
    "Microphone USB"
  ) : online ? (
    <>
      Bluetooth
      {battery && (
        <BatteryLabel charge={{ ...battery, fill: battery.percentage }} />
      )}
    </>
  ) : (
    "Déconnecté"
  )
  return (
    <div className="max-w-3xl">
      <PageHeader title={microphone.name} detail={detail} />
      <div className="grid grid-cols-[14rem_minmax(0,1fr)] items-start gap-10 pt-6">
        <Render microphone={microphone} />
        {online ? (
          <div className="space-y-8">
            <AudioSection title="Micro" flow="input" audio={audio} />
            {!bluetooth && (
              <AudioSection title="Prise casque" flow="output" audio={audio} />
            )}
          </div>
        ) : (
          <p className="text-sm text-muted-foreground">
            Allumez le micro et connectez-le à ce PC pour le régler.
          </p>
        )}
      </div>
    </div>
  )
}

/** The microphone over a soft light, without which black on black disappears. */
function Render({ microphone }: { microphone: Microphone }) {
  const { bluetooth, name } = microphone
  const image = useReading(
    async () => (await api.namedRender(name)) ?? "",
    true,
    [name]
  )
  return (
    <div className="flex min-h-72 items-center justify-center bg-radial from-foreground/20 to-transparent to-70%">
      {bluetooth && image.value === "" && (
        <ClipMicrophoneRender name={name} />
      )}
      {image.value && (
        <img
          src={image.value}
          alt={name}
          draggable={false}
          className="max-h-72 animate-in duration-300 select-none fade-in-0"
        />
      )}
    </div>
  )
}
