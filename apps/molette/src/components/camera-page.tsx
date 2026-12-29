import { useEffect, useRef, useState } from "react"
import { toast } from "sonner"
import { PageHeader } from "@/components/page-header"
import { Section, SliderRow } from "@/components/row"
import { Button } from "@/components/ui/button"
import { Skeleton } from "@/components/ui/skeleton"
import { attempt, useReading } from "@/hooks"
import { api } from "@/lib/api"
import { cameraControlLabel } from "@/lib/labels"
import type { Camera, CameraControl } from "@/lib/types"

const LENS = new Set(["zoom", "pan", "tilt", "focus", "exposure"])

export function CameraPage({ camera }: { camera: Camera }) {
  const controls = useReading(() => api.readCamera(camera.id), true, [
    camera.id,
  ])
  const writing = useRef(false)

  const patch = (name: string, change: Partial<CameraControl>) =>
    controls.value &&
    controls.setValue(
      controls.value.map((c) => (c.name === name ? { ...c, ...change } : c))
    )

  /** Follows the slider live, dropping steps while a write is in flight. */
  const preview = async (name: string, value: number) => {
    patch(name, { value })
    if (writing.current) return
    writing.current = true
    await api.setCamera(camera, name, value, false).catch(() => undefined)
    writing.current = false
  }
  const commit = async (name: string, value: number) => {
    patch(name, { value })
    if (!(await attempt(api.setCamera(camera, name, value, true))))
      controls.reload()
  }
  const toggleAuto = async ({ name, auto }: CameraControl) => {
    if (!auto) return
    patch(name, { auto: { ...auto, on: !auto.on } })
    await attempt(api.setCamera(camera, auto.name, auto.on ? 0 : 1, true))
    controls.reload()
  }

  const rows = (list: CameraControl[]) =>
    list.map((control) => (
      <SliderRow
        key={control.name}
        label={cameraControlLabel(control.name)}
        value={control.value}
        min={control.min}
        max={control.max}
        disabled={control.auto?.on ?? false}
        onChange={(value) => void preview(control.name, value)}
        onCommit={(value) => void commit(control.name, value)}
      >
        {control.auto && (
          <Button
            variant="ghost"
            size="sm"
            aria-pressed={control.auto.on}
            aria-label={`${cameraControlLabel(control.name)} automatique`}
            className="text-muted-foreground aria-pressed:bg-accent aria-pressed:text-foreground"
            onClick={() => void toggleAuto(control)}
          >
            Auto
          </Button>
        )}
      </SliderRow>
    ))

  const specs = [
    camera.maxResolution && `${camera.maxResolution[1]}p`,
    camera.maxFps && `${camera.maxFps} i/s`,
  ]

  return (
    <div className="max-w-2xl">
      <PageHeader title={camera.name} detail={specs.filter(Boolean).join(" · ")} />
      <div className="space-y-8 pt-6">
        <Preview camera={camera} />
        {controls.value ? (
          <>
            <Section title="Objectif">
              {rows(controls.value.filter((c) => LENS.has(c.name)))}
            </Section>
            <Section title="Image">
              {rows(controls.value.filter((c) => !LENS.has(c.name)))}
            </Section>
            <Button
              variant="outline"
              size="sm"
              onClick={() =>
                void attempt(api.resetCamera(camera)).then(controls.reload)
              }
            >
              Rétablir les réglages d’origine
            </Button>
          </>
        ) : controls.error ? (
          <p className="text-sm text-muted-foreground">{controls.error}.</p>
        ) : (
          <Skeleton className="h-40 w-full" />
        )}
      </div>
    </div>
  )
}

/** Opens this webcam. Browsers only name cameras once one was granted. */
async function openCamera(name: string): Promise<MediaStream> {
  const media = navigator.mediaDevices
  const first = await media.getUserMedia({ video: true })
  const wanted = (await media.enumerateDevices()).find(
    (d) => d.kind === "videoinput" && d.label.startsWith(name)
  )
  const opened = first.getVideoTracks()[0]?.getSettings().deviceId
  if (!wanted || wanted.deviceId === opened) return first
  first.getTracks().forEach((track) => track.stop())
  return media.getUserMedia({ video: { deviceId: { exact: wanted.deviceId } } })
}

/** The live image, opened only on request: it turns the camera light on. */
function Preview({ camera }: { camera: Camera }) {
  const [stream, setStream] = useState<MediaStream | null>(null)
  const image = useReading(() => api.cameraRender(camera.model), true, [
    camera.model,
  ])

  useEffect(
    () => () => stream?.getTracks().forEach((track) => track.stop()),
    [stream]
  )

  const start = () =>
    openCamera(camera.name)
      .then(setStream)
      .catch(() =>
        toast.error("Aperçu indisponible. La caméra est peut-être déjà utilisée")
      )

  return (
    <div className="relative flex aspect-video items-center justify-center overflow-hidden rounded-xl bg-card">
      {stream ? (
        <video
          autoPlay
          muted
          playsInline
          ref={(node) => {
            if (node && node.srcObject !== stream) node.srcObject = stream
          }}
          className="size-full object-cover"
        />
      ) : (
        image.value && (
          <img
            src={image.value}
            alt=""
            draggable={false}
            className="max-h-3/5 max-w-3/5 select-none"
          />
        )
      )}
      <Button
        variant="secondary"
        size="sm"
        className="absolute right-3 bottom-3"
        onClick={() => (stream ? setStream(null) : void start())}
      >
        {stream ? "Arrêter l’aperçu" : "Afficher l’aperçu"}
      </Button>
    </div>
  )
}
