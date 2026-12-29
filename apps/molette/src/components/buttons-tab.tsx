import { ChevronDown, Trash2 } from "lucide-react"
import { useState } from "react"
import { ActionPicker } from "@/components/action-picker"
import { Help } from "@/components/row"
import { Button } from "@/components/ui/button"
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectLabel,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { attempt, useReading } from "@/hooks"
import { api } from "@/lib/api"
import { actionLabel, appName, buttonLabel, DIRECTIONS } from "@/lib/labels"
import type {
  ActionRef,
  ActionValue,
  AppRef,
  ButtonInfo,
  CatalogEntry,
  Device,
} from "@/lib/types"
import { cn } from "@/lib/utils"

const EVERYWHERE = "*"

export function ButtonsTab({
  device,
  catalog,
  apps,
}: {
  device: Device
  catalog: CatalogEntry[]
  apps: AppRef[]
}) {
  const [active, setActive] = useState<string | null>(null)
  const [scope, setScope] = useState(EVERYWHERE)
  const profile = scope === EVERYWHERE ? null : scope
  const saved = device.profiles.find((p) => p.app === profile)

  return (
    <div className="grid grid-cols-[minmax(0,5fr)_minmax(0,6fr)] items-start gap-10">
      <DeviceMap device={device} active={active} onActivate={setActive} />
      <div>
        <div className="mb-4 flex items-center gap-2">
          <ScopeSelect
            device={device}
            apps={apps}
            scope={scope}
            onChange={setScope}
          />
          <Help about="Réglages par application">
            Choisissez une application pour y donner un autre rôle à vos
            boutons. Ceux que vous ne changez pas gardent leur rôle habituel,
            affiché en gris.
          </Help>
          {saved && (
            <Button
              variant="ghost"
              size="icon"
              aria-label="Supprimer la personnalisation de cette application"
              onClick={() =>
                void attempt(api.removeProfile(device.key, saved.app)).then(
                  (done) => done && setScope(EVERYWHERE)
                )
              }
            >
              <Trash2 />
            </Button>
          )}
        </div>
        <ul className="divide-y divide-border/60 border-y border-border/60">
          {device.buttons.map((button) => (
            <ButtonItem
              key={button.id}
              device={device}
              button={button}
              catalog={catalog}
              apps={apps}
              profile={profile}
              override={saved?.overrides[button.id]}
              active={active === button.id}
              onActivate={setActive}
            />
          ))}
        </ul>
      </div>
    </div>
  )
}

/** Which application the bindings below apply to. */
function ScopeSelect({
  device,
  apps,
  scope,
  onChange,
}: {
  device: Device
  apps: AppRef[]
  scope: string
  onChange: (scope: string) => void
}) {
  const customized = device.profiles.map((p) => p.app)
  const recent = apps.map((app) => app.id).filter((id) => !customized.includes(id))
  // Keep the chosen app listed once it leaves the recent ones.
  if (![EVERYWHERE, ...customized, ...recent].includes(scope)) recent.push(scope)

  const group = (title: string, ids: string[]) =>
    ids.length > 0 && (
      <SelectGroup>
        <SelectLabel>{title}</SelectLabel>
        {ids.map((id) => (
          <SelectItem key={id} value={id}>
            {appName(id, apps)}
          </SelectItem>
        ))}
      </SelectGroup>
    )

  return (
    <Select value={scope} onValueChange={onChange}>
      <SelectTrigger aria-label="Application concernée" className="w-full">
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value={EVERYWHERE}>Toutes les applications</SelectItem>
        {group("Personnalisées", customized)}
        {group("Utilisées récemment", recent)}
      </SelectContent>
    </Select>
  )
}

function DeviceMap({
  device,
  active,
  onActivate,
}: {
  device: Device
  active: string | null
  onActivate: (id: string | null) => void
}) {
  const image = useReading(() => api.render(device.key, "buttons"), true, [
    device.key,
    device.hotspots.length,
  ])
  if (!image.value) return <div className="h-[56vh]" />
  return (
    <div className="sticky top-9 flex justify-center">
      <div className="relative">
        <img
          src={image.value}
          alt={device.modelName}
          draggable={false}
          className="max-h-[56vh] w-auto select-none"
        />
        {device.hotspots.map((spot) => (
          <span
            key={spot.buttons.join()}
            aria-hidden
            onPointerEnter={() => onActivate(spot.buttons[0] ?? null)}
            onPointerLeave={() => onActivate(null)}
            style={{ left: `${spot.x}%`, top: `${spot.y}%` }}
            className="absolute flex size-8 -translate-1/2 items-center justify-center"
          >
            <span
              className={cn(
                "size-2.5 rounded-full bg-white ring-4 ring-black/50 transition-[scale,box-shadow] duration-200 ease-out",
                active !== null &&
                  spot.buttons.includes(active) &&
                  "scale-140 ring-8 ring-white/25"
              )}
            />
          </span>
        ))}
      </div>
    </div>
  )
}

function ButtonItem({
  device,
  button,
  catalog,
  apps,
  profile,
  override,
  active,
  onActivate,
}: {
  device: Device
  button: ButtonInfo
  catalog: CatalogEntry[]
  apps: AppRef[]
  profile: string | null
  override: ActionRef | undefined
  active: boolean
  onActivate: (id: string | null) => void
}) {
  const { binding } = button
  const gestures = binding.kind === "gesture" ? binding.directions : null
  const base = binding.kind === "gesture" ? binding.directions.Click : binding.action
  const shown = override ?? base
  const inherited = profile !== null && !override
  const everywhere = profile === null

  const bind = (action: ActionValue | null) =>
    void attempt(api.setBinding(device.key, button.id, action, profile))

  const resetLabel = everywhere
    ? button.isDefault
      ? undefined
      : "Action par défaut"
    : override && "Comme partout ailleurs"

  return (
    <li
      onPointerEnter={() => onActivate(button.id)}
      onPointerLeave={() => onActivate(null)}
      onFocus={() => onActivate(button.id)}
      onBlur={() => onActivate(null)}
      className="py-2"
    >
      <div className="flex min-h-9 items-center justify-between gap-4">
        <span
          className={cn(
            "shrink-0 text-sm transition-colors",
            active ? "text-foreground" : "text-muted-foreground"
          )}
        >
          {buttonLabel(button.id)}
        </span>
        <div className="flex min-w-0 items-center gap-1">
          {gestures && everywhere && (
            <Help about="Gestes">
              Maintenez ce bouton et déplacez la souris : chaque direction lance
              une action différente. Un appui sans mouvement lance l’appui
              simple.
            </Help>
          )}
          {button.gestureCapable && everywhere && (
            <Button
              variant="ghost"
              size="sm"
              className="text-muted-foreground"
              onClick={() =>
                void attempt(
                  api.setGestureMode(device.key, button.id, !gestures)
                )
              }
            >
              {gestures ? "Retirer les gestes" : "Gestes"}
            </Button>
          )}
          {!(gestures && everywhere) && (
            <ActionPicker
              current={shown}
              catalog={catalog}
              apps={apps}
              resetLabel={resetLabel}
              canHold={!gestures && !button.id.startsWith("ThumbwheelScroll")}
              onPick={bind}
            >
              <PickerTrigger
                label={gestures && inherited ? "Gestes" : actionLabel(shown)}
                muted={inherited}
              />
            </ActionPicker>
          )}
        </div>
      </div>
      {gestures && everywhere && (
        <ul className="my-1 ml-1 border-l border-border pl-4">
          {DIRECTIONS.map(([direction, label]) => (
            <li
              key={direction}
              className="flex min-h-9 items-center justify-between gap-4"
            >
              <span className="shrink-0 text-sm text-muted-foreground">
                {label}
              </span>
              <ActionPicker
                current={gestures[direction]}
                catalog={catalog}
                apps={apps}
                onPick={(action) =>
                  action !== null &&
                  void attempt(
                    api.setGesture(device.key, button.id, direction, action)
                  )
                }
              >
                <PickerTrigger label={actionLabel(gestures[direction])} />
              </ActionPicker>
            </li>
          ))}
        </ul>
      )}
    </li>
  )
}

function PickerTrigger({
  label,
  muted,
  ...props
}: React.ComponentProps<typeof Button> & { label: string; muted?: boolean }) {
  return (
    <Button
      variant="ghost"
      size="sm"
      className={cn("min-w-0 shrink", muted && "text-muted-foreground")}
      {...props}
    >
      {/* A new key replays the entrance, which confirms the change. */}
      <span
        key={label}
        className="animate-in truncate duration-200 fade-in-0 slide-in-from-bottom-1"
      >
        {label}
      </span>
      <ChevronDown className="opacity-50 transition-transform group-aria-expanded/button:rotate-180" />
    </Button>
  )
}
