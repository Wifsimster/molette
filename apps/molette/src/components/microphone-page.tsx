import { AudioSection, useAudio } from "@/components/audio-section"
import { PageHeader } from "@/components/page-header"
import { useReading } from "@/hooks"
import { api } from "@/lib/api"
import type { Microphone } from "@/lib/types"

export function MicrophonePage({ microphone }: { microphone: Microphone }) {
  const audio = useAudio(microphone.name)
  return (
    <div className="max-w-3xl">
      <PageHeader title={microphone.name} detail="Microphone USB" />
      <div className="grid grid-cols-[14rem_minmax(0,1fr)] items-start gap-10 pt-6">
        <Render name={microphone.name} />
        <div className="space-y-8">
          <AudioSection title="Micro" flow="input" audio={audio} />
          <AudioSection title="Prise casque" flow="output" audio={audio} />
        </div>
      </div>
    </div>
  )
}

/** The microphone over a soft light, without which black on black disappears. */
function Render({ name }: { name: string }) {
  const image = useReading(() => api.microphoneRender(name), true, [name])
  return (
    <div className="flex min-h-72 items-center justify-center bg-radial from-foreground/20 to-transparent to-70%">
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
