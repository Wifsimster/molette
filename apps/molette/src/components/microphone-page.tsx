import { AudioSection, useAudio } from "@/components/audio-section"
import { PageHeader } from "@/components/page-header"
import type { Microphone } from "@/lib/types"

export function MicrophonePage({ microphone }: { microphone: Microphone }) {
  const audio = useAudio(microphone.name)
  return (
    <div className="max-w-3xl">
      <PageHeader title={microphone.name} detail="Microphone USB" />
      <div className="grid grid-cols-[14rem_minmax(0,1fr)] items-start gap-10 pt-6">
        <div className="flex min-h-72 items-center justify-center bg-radial from-foreground/20 to-transparent to-70%">
          <Yeti />
        </div>
        <div className="space-y-8">
          <AudioSection title="Micro" flow="input" audio={audio} />
          <AudioSection title="Prise casque" flow="output" audio={audio} />
        </div>
      </div>
    </div>
  )
}

/** Drawn, because Logitech's pictures are not in the image cache. */
function Yeti() {
  return (
    <svg viewBox="0 0 120 260" aria-hidden className="h-72">
      <defs>
        <linearGradient id="yeti-body">
          <stop offset="0" stopColor="#1b1c1f" />
          <stop offset="0.28" stopColor="#4a4c52" />
          <stop offset="0.6" stopColor="#27282c" />
          <stop offset="1" stopColor="#0f1012" />
        </linearGradient>
        <linearGradient id="yeti-band">
          <stop offset="0" stopColor="#4b4d52" />
          <stop offset="0.3" stopColor="#b9bbc0" />
          <stop offset="1" stopColor="#3a3b40" />
        </linearGradient>
        <pattern
          id="yeti-grille"
          width="5"
          height="5"
          patternUnits="userSpaceOnUse"
          patternTransform="rotate(45)"
        >
          <path d="M0 0H5M0 0V5" stroke="#0a0a0b" strokeWidth="2.2" />
        </pattern>
      </defs>
      <path d="M28 58a32 32 0 0 1 64 0v54H28z" fill="url(#yeti-body)" />
      <path d="M28 58a32 32 0 0 1 64 0v54H28z" fill="url(#yeti-grille)" />
      <path d="M58 26h4v86h-4z" fill="url(#yeti-band)" opacity="0.7" />
      <path d="M26 110h68v7H26z" fill="url(#yeti-band)" />
      <path
        d="M28 117h64v105a10 10 0 0 1-10 10H38a10 10 0 0 1-10-10z"
        fill="url(#yeti-body)"
      />
      <circle cx="60" cy="140" r="5" fill="#0c0c0e" stroke="#6d6f75" />
      <circle cx="60" cy="140" r="1.8" fill="var(--success)" />
      <circle
        cx="60"
        cy="170"
        r="11"
        fill="#17181a"
        stroke="#85878d"
        strokeWidth="1.5"
      />
      <path
        d="M60 161v6"
        stroke="#d6d7da"
        strokeWidth="1.8"
        strokeLinecap="round"
      />
      <path
        d="M46 204h28"
        stroke="#6d6f75"
        strokeWidth="1.5"
        strokeLinecap="round"
      />
      <path d="M52 232h16v14H52z" fill="url(#yeti-band)" />
    </svg>
  )
}
