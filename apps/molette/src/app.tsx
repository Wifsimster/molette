import { Headphones, Keyboard, Mouse, Settings2, Video } from "lucide-react"
import { useEffect, useState, type ReactNode } from "react"
import { BatteryIcon } from "@/components/battery"
import { CameraPage } from "@/components/camera-page"
import { DevicePage } from "@/components/device-page"
import { HeadsetPage } from "@/components/headset-page"
import { KeyboardPage } from "@/components/keyboard-page"
import { Logo } from "@/components/logo"
import { SettingsPage } from "@/components/settings-page"
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Toaster } from "@/components/ui/sonner"
import { attempt, useAppState, useReading } from "@/hooks"
import { api } from "@/lib/api"
import { chargeOf } from "@/lib/battery"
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
  const keyboards = useReading(api.keyboards, true, [])
  const [chosen, setChosen] = useState<string | null>(null)

  const { reload: rescanCameras } = cameras
  const { reload: rescanHeadsets } = headsets
  const { reload: rescanKeyboards } = keyboards
  useEffect(() => {
    const rescan = () => {
      rescanCameras()
      rescanHeadsets()
      rescanKeyboards()
    }
    window.addEventListener("focus", rescan)
    const timer = setInterval(() => {
      if (!document.hidden) rescan()
    }, RESCAN_MS)
    return () => {
      window.removeEventListener("focus", rescan)
      clearInterval(timer)
    }
  }, [rescanCameras, rescanHeadsets, rescanKeyboards])

  if (!state) return null

  const { devices } = state
  const webcams = cameras.value ?? []
  const audio = headsets.value ?? []
  const typing = keyboards.value ?? []
  const pages = [
    ...devices.map((d) => d.key),
    ...typing.map((k) => k.id),
    ...audio.map((h) => h.id),
    ...webcams.map((c) => c.id),
  ]
  const page =
    chosen === SETTINGS || (chosen && pages.includes(chosen))
      ? chosen
      : pages[0]
  const device = devices.find((d) => d.key === page)
  const keyboard = typing.find((k) => k.id === page)
  const headset = audio.find((h) => h.id === page)
  const camera = webcams.find((c) => c.id === page)

  return (
    <div className="flex h-full">
      <nav
        aria-label="Appareils"
        className="glider-nav relative isolate flex w-56 shrink-0 flex-col gap-0.5 border-r border-border/60 p-3"
      >
        {devices.map((d) => {
          const charge = d.online && d.battery ? chargeOf(d.battery) : null
          return (
            <NavItem
              key={d.key}
              icon={ICONS[d.kind] ?? Mouse}
              current={d.key === page}
              onClick={() => setChosen(d.key)}
              trailing={charge && <BatteryIcon charge={charge} />}
            >
              {d.name}
            </NavItem>
          )
        })}
        {typing.map((k) => (
          <NavItem
            key={k.id}
            icon={Keyboard}
            current={k.id === page}
            onClick={() => setChosen(k.id)}
            trailing={
              k.online && (
                <BatteryIcon
                  charge={{ ...k.battery, fill: k.battery.percentage ?? 100 }}
                />
              )
            }
          >
            {k.name}
          </NavItem>
        ))}
        {audio.map((h) => (
          <NavItem
            key={h.id}
            icon={Headphones}
            current={h.id === page}
            onClick={() => setChosen(h.id)}
            trailing={
              h.battery && (
                <BatteryIcon
                  charge={{ ...h.battery, fill: h.battery.percentage }}
                />
              )
            }
          >
            {h.name.replace(/ LIGHTSPEED$/, "")}
          </NavItem>
        ))}
        {webcams.map((c) => (
          <NavItem
            key={c.id}
            icon={Video}
            current={c.id === page}
            onClick={() => setChosen(c.id)}
          >
            {c.name.replace(/^Logitech /, "")}
          </NavItem>
        ))}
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
          className="mx-auto max-w-5xl animate-in px-10 py-9 duration-200 fade-in-0"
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
          {camera && <CameraPage key={camera.id} camera={camera} />}
          {!page && <Empty scanning={state.scanning} />}
        </div>
      </main>
      <Toaster position="bottom-right" />
    </div>
  )
}

function NavItem({
  icon: Icon,
  current,
  trailing,
  onClick,
  children,
}: {
  icon: typeof Mouse
  current: boolean
  trailing?: ReactNode
  onClick: () => void
  children: ReactNode
}) {
  return (
    <button
      type="button"
      aria-current={current ? "page" : undefined}
      onClick={onClick}
      className={cn(
        "group flex h-9 items-center gap-2.5 rounded-lg px-2.5 text-left text-sm text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring",
        current && "text-foreground"
      )}
    >
      <Icon className="size-4 shrink-0 transition-transform group-active:scale-90" />
      <span className="min-w-0 flex-1 truncate">{children}</span>
      {trailing}
    </button>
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
