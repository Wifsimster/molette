import {
  Headphones,
  Keyboard,
  Mic,
  Mouse,
  Presentation,
  Settings2,
  Video,
} from "lucide-react"
import { useEffect, useState } from "react"
import { CameraPage } from "@/components/camera-page"
import { DeviceNav, NavItem, type NavDevice } from "@/components/device-nav"
import { DevicePage } from "@/components/device-page"
import { HeadsetPage } from "@/components/headset-page"
import { KeyboardPage } from "@/components/keyboard-page"
import { Logo } from "@/components/logo"
import { MicrophonePage } from "@/components/microphone-page"
import { PresenterPage } from "@/components/presenter-page"
import { SettingsPage } from "@/components/settings-page"
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Toaster } from "@/components/ui/sonner"
import { attempt, useAppState, useReading } from "@/hooks"
import { api } from "@/lib/api"
import { chargeOf } from "@/lib/battery"
import { inOrder, loadOrder, reorder, saveOrder } from "@/lib/order"
import type { AppState } from "@/lib/types"
import { cn } from "@/lib/utils"

const SETTINGS = "settings"
/** Webcams, headsets and keyboards come and go without telling the agent. */
const RESCAN_MS = 30_000

const ICONS: Record<string, typeof Mouse> = {
  Keyboard,
  Numpad: Keyboard,
  Headset: Headphones,
}

export function App() {
  const state = useAppState()
  const catalog = useReading(api.catalog, true, [])
  const cameras = useReading(api.cameras, true, [])
  const headsets = useReading(api.headsets, true, [])
  const microphones = useReading(api.microphones, true, [])
  const keyboards = useReading(api.keyboards, true, [])
  // Its settings live in the config, which `state` follows.
  const presenters = useReading(api.presenters, true, [state])
  const [chosen, setChosen] = useState<string | null>(null)
  const [order, setOrder] = useState(loadOrder)
  const [dragging, setDragging] = useState(false)

  const { reload: rescanCameras } = cameras
  const { reload: rescanHeadsets } = headsets
  const { reload: rescanMicrophones } = microphones
  const { reload: rescanPresenters } = presenters
  const { reload: rescanKeyboards } = keyboards
  useEffect(() => {
    const rescan = () => {
      rescanCameras()
      rescanHeadsets()
      rescanMicrophones()
      rescanKeyboards()
      rescanPresenters()
    }
    window.addEventListener("focus", rescan)
    const timer = setInterval(() => {
      if (!document.hidden) rescan()
    }, RESCAN_MS)
    return () => {
      window.removeEventListener("focus", rescan)
      clearInterval(timer)
    }
  }, [
    rescanCameras,
    rescanHeadsets,
    rescanMicrophones,
    rescanKeyboards,
    rescanPresenters,
  ])

  if (!state) return null

  const { devices } = state
  const webcams = cameras.value ?? []
  const audio = headsets.value ?? []
  const recording = microphones.value ?? []
  const typing = keyboards.value ?? []
  const remotes = presenters.value ?? []
  const listed: NavDevice[] = [
    ...devices.map((d) => ({
      id: d.key,
      slot: d.key,
      name: d.name,
      icon: ICONS[d.kind] ?? Mouse,
      charge: d.online && d.battery ? chargeOf(d.battery) : null,
    })),
    ...typing.map((k) => ({
      id: k.id,
      slot: k.name,
      name: k.name,
      icon: Keyboard,
      charge: k.online
        ? { ...k.battery, fill: k.battery.percentage ?? 100 }
        : null,
    })),
    ...audio.map((h) => ({
      id: h.id,
      slot: h.model,
      name: h.name.replace(/ (LIGHTSPEED|by Shokz)$/, ""),
      icon: Headphones,
      charge: h.battery && { ...h.battery, fill: h.battery.percentage },
    })),
    ...recording.map((m) => ({
      id: m.id,
      slot: m.id,
      name: m.name,
      icon: Mic,
      charge: m.battery && { ...m.battery, fill: m.battery.percentage },
    })),
    ...remotes.map((r) => ({
      id: r.id,
      slot: r.id,
      name: r.name,
      icon: Presentation,
      charge: null,
    })),
    ...webcams.map((c) => ({
      id: c.id,
      slot: c.name,
      name: c.name.replace(/^Logitech /, ""),
      icon: Video,
      charge: null,
    })),
  ]
  const sorted = inOrder(listed, order)
  const page =
    chosen === SETTINGS || listed.some((d) => d.id === chosen)
      ? chosen
      : // Not the first on screen, which moves while dragging.
        listed[0]?.id
  const device = devices.find((d) => d.key === page)
  const keyboard = typing.find((k) => k.id === page)
  const headset = audio.find((h) => h.id === page)
  const microphone = recording.find((m) => m.id === page)
  const presenter = remotes.find((r) => r.id === page)
  const camera = webcams.find((c) => c.id === page)

  return (
    <div className="flex h-full">
      <nav
        aria-label="Appareils"
        className={cn(
          "relative isolate flex w-56 shrink-0 flex-col gap-0.5 border-r border-border/60 p-3 pt-1",
          !dragging && "glider-nav"
        )}
      >
        <DeviceNav
          devices={sorted}
          page={page}
          onOpen={setChosen}
          onReorder={(shown) => {
            const next = reorder(
              order,
              shown.map((d) => d.slot)
            )
            setOrder(next)
            saveOrder(next)
          }}
          onDragging={setDragging}
        />
        <div className="flex-1" />
        {state.update && <UpdateReady version={state.update} />}
        <NavItem
          icon={Settings2}
          current={page === SETTINGS}
          onClick={() => setChosen(SETTINGS)}
        >
          Réglages
        </NavItem>
      </nav>
      <main className="min-w-0 flex-1 overflow-y-auto">
        <div
          key={page}
          className="mx-auto max-w-5xl animate-in px-10 pt-2 pb-9 duration-200 fade-in-0"
        >
          <Problem state={state} />
          {page === SETTINGS && (
            <SettingsPage
              state={state}
              batteries={[
                ...devices
                  .filter((d) => !d.online || d.battery)
                  .map(({ key, name }) => ({ id: key, name })),
                ...typing.map(({ name }) => ({ id: name, name })),
                ...audio.map(({ model, name }) => ({ id: model, name })),
                ...recording
                  .filter((m) => m.bluetooth)
                  .map(({ id, name }) => ({ id, name })),
              ]}
            />
          )}
          {device && (
            <DevicePage
              key={device.key}
              device={device}
              catalog={catalog.value ?? []}
              apps={state.recentApps}
            />
          )}
          {keyboard && <KeyboardPage key={keyboard.id} keyboard={keyboard} />}
          {headset && <HeadsetPage key={headset.id} headset={headset} />}
          {microphone && (
            <MicrophonePage key={microphone.id} microphone={microphone} />
          )}
          {presenter && (
            <PresenterPage
              key={presenter.id}
              presenter={presenter}
              catalog={catalog.value ?? []}
              apps={state.recentApps}
            />
          )}
          {camera && <CameraPage key={camera.id} camera={camera} />}
          {!page && <Empty scanning={state.scanning} />}
        </div>
      </main>
      <Toaster position="bottom-right" />
    </div>
  )
}

/** The update installs itself when the window closes; this is for now. */
function UpdateReady({ version }: { version: string }) {
  const [busy, setBusy] = useState(false)
  const install = async () => {
    setBusy(true)
    if (!(await attempt(api.installUpdate()))) setBusy(false)
  }
  return (
    <div className="mb-2 animate-in space-y-2 rounded-lg border bg-card p-3 text-sm fade-in-0 slide-in-from-bottom-2">
      <p>Molette {version} est prêt</p>
      <Button
        size="sm"
        className="w-full"
        disabled={busy}
        onClick={() => void install()}
      >
        {busy ? "Installation…" : "Redémarrer"}
      </Button>
    </div>
  )
}

function problemOf(state: AppState): [string, string] | null {
  if (state.configError) return ["Configuration illisible", state.configError]
  switch (state.link) {
    case "unreachable":
      return [
        "Le service d’arrière-plan est arrêté",
        "Molette essaie de le relancer. Vos réglages s’appliqueront à son retour.",
      ]
    case "agentNewer":
      return [
        "Une version plus récente de Molette est installée",
        "Fermez cette fenêtre, puis ouvrez Molette de nouveau.",
      ]
    case "agentOlder":
      return [
        "Le service d’arrière-plan date d’une version précédente",
        "Quittez Molette depuis la zone de notification, puis ouvrez-le de nouveau.",
      ]
    default:
      return null
  }
}

function Problem({ state }: { state: AppState }) {
  const problem = problemOf(state)
  if (!problem) return null
  return (
    <Alert className="mb-8">
      <AlertTitle>{problem[0]}</AlertTitle>
      <AlertDescription>{problem[1]}</AlertDescription>
    </Alert>
  )
}

function Empty({ scanning }: { scanning: boolean }) {
  return (
    <div className="flex h-[60vh] flex-col items-center justify-center gap-1 text-center text-sm">
      <Logo
        rolling={scanning}
        className={cn("mb-4 size-12", !scanning && "text-muted-foreground")}
      />
      <p>{scanning ? "Recherche des appareils…" : "Aucun appareil trouvé"}</p>
      {!scanning && (
        <p className="text-muted-foreground">
          Branchez un récepteur Logi Bolt ou Unifying, ou allumez l’appareil.
        </p>
      )}
    </div>
  )
}
