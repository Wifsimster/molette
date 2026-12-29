import { Check, Mic, MicOff, Volume2, VolumeX } from "lucide-react"
import { useEffect, useRef, useState, type ReactNode } from "react"
import { Row, Section, SliderRow } from "@/components/row"
import { Button } from "@/components/ui/button"
import { attempt, useReading } from "@/hooks"
import { api } from "@/lib/api"
import { meterFill } from "@/lib/audio"
import type { AudioEndpoint } from "@/lib/types"

/** The volume also changes from the device, the keyboard or Windows. */
const REFRESH_MS = 1000

/** Both directions of a device, read again while the page is open. */
export function useAudio(name: string) {
  const { value, setValue, reload } = useReading(
    () => api.readAudio(name),
    true,
    [name]
  )
  // Reading while a slider moves would pull it back.
  const held = useRef(false)

  useEffect(() => {
    const timer = setInterval(() => {
      if (!document.hidden && !held.current) reload()
    }, REFRESH_MS)
    return () => clearInterval(timer)
  }, [reload])

  const show = (id: string, change: Partial<AudioEndpoint>) =>
    value && setValue(value.map((e) => (e.id === id ? { ...e, ...change } : e)))
  return { endpoints: value ?? [], held, show, reload }
}

/** Volume, mute and default device for one direction, then `children`. */
export function AudioSection({
  title,
  flow,
  audio: { endpoints, held, show, reload },
  children,
}: {
  title: string
  flow: AudioEndpoint["flow"]
  audio: ReturnType<typeof useAudio>
  children?: ReactNode
}) {
  const writing = useRef(false)
  const endpoint = endpoints.find((e) => e.flow === flow)
  if (!endpoint)
    return children ? <Section title={title}>{children}</Section> : null
  const { id, volume, muted } = endpoint
  const input = flow === "input"

  /** Follows the slider live, dropping steps while a write is in flight. */
  const preview = async (volume: number) => {
    held.current = true
    show(id, { volume })
    if (writing.current) return
    writing.current = true
    await api.setVolume(id, volume).catch(() => undefined)
    writing.current = false
  }
  const commit = async (volume: number) => {
    show(id, { volume })
    await attempt(api.setVolume(id, volume))
    held.current = false
    reload()
  }
  const write = async (change: Partial<AudioEndpoint>, work: Promise<void>) => {
    show(id, change)
    await attempt(work)
    reload()
  }
  const Icon = input ? (muted ? MicOff : Mic) : muted ? VolumeX : Volume2

  return (
    <Section title={title}>
      <SliderRow
        label={input ? "Niveau du micro" : "Volume"}
        value={volume}
        min={0}
        max={100}
        format={(level) => (muted ? "Coupé" : `${level} %`)}
        onChange={(level) => void preview(level)}
        onCommit={(level) => void commit(level)}
      >
        <Button
          variant="ghost"
          size="icon-sm"
          aria-pressed={muted}
          aria-label={input ? "Couper le micro" : "Couper le son"}
          className="text-muted-foreground aria-pressed:text-destructive"
          onClick={() =>
            void write({ muted: !muted }, api.setMuted(id, !muted))
          }
        >
          <Icon />
        </Button>
      </SliderRow>
      <Row
        label={input ? "Micro par défaut" : "Sortie par défaut"}
        help={
          input
            ? "Le micro que les applications et les appels utilisent, sauf si vous en choisissez un autre dans leurs réglages."
            : "La sortie que les applications et les appels utilisent, sauf si vous en choisissez une autre dans leurs réglages."
        }
      >
        {endpoint.default ? (
          <span className="flex h-8 items-center gap-1.5 text-sm text-muted-foreground">
            <Check className="size-4" />
            {input ? "Utilisé" : "Utilisée"}
          </span>
        ) : (
          <Button
            variant="outline"
            size="sm"
            onClick={() => void write({ default: true }, api.setDefault(id))}
          >
            Utiliser
          </Button>
        )}
      </Row>
      {input && <LevelRow key={id} id={id} />}
      {children}
    </Section>
  )
}

/** Listens only on request: Windows shows the microphone as in use. */
function LevelRow({ id }: { id: string }) {
  const [watching, setWatching] = useState(false)
  const [level, setLevel] = useState(0)

  useEffect(() => {
    if (!watching) return
    let current = true
    void attempt(
      api.watchMicrophone(id, (next) => current && setLevel(next))
    ).then(() => current && setWatching(false))
    return () => {
      current = false
      setLevel(0)
      void api.unwatchMicrophone()
    }
  }, [id, watching])

  return (
    <Row
      label="Essai du micro"
      help="Parlez normalement : la barre doit rester dans le vert. Dans l’orange ou le rouge, baissez le niveau ou éloignez-vous. Rien n’est enregistré."
    >
      {watching && (
        <div
          role="meter"
          aria-label="Niveau capté"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(meterFill(level))}
          className="h-1.5 w-56 overflow-hidden rounded-full bg-muted"
        >
          <div
            style={{ clipPath: `inset(0 ${100 - meterFill(level)}% 0 0)` }}
            className="size-full bg-linear-to-r from-success from-70% via-warning via-85% to-destructive transition-[clip-path] duration-75 ease-linear"
          />
        </div>
      )}
      <Button
        variant="outline"
        size="sm"
        onClick={() => setWatching(!watching)}
      >
        {watching ? "Arrêter" : "Tester"}
      </Button>
    </Row>
  )
}
