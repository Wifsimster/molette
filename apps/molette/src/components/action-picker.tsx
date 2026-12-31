import {
  AppWindow,
  ArrowLeft,
  ChevronDown,
  Keyboard,
  RotateCcw,
  Type,
} from "lucide-react"
import {
  useEffect,
  useId,
  useState,
  type KeyboardEvent,
  type ReactNode,
} from "react"
import { Help } from "@/components/row"
import { Button } from "@/components/ui/button"
import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/components/ui/command"
import { Input } from "@/components/ui/input"
import { Switch } from "@/components/ui/switch"
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover"
import {
  actionLabel,
  appName,
  CATEGORIES,
  HIDDEN_ACTIONS,
  sameAction,
  shortcutLabel,
} from "@/lib/labels"
import { attempt } from "@/hooks"
import { api } from "@/lib/api"
import { recordShortcut, shortcutAction, type Chord } from "@/lib/shortcut"
import type { ActionRef, ActionValue, AppRef, CatalogEntry } from "@/lib/types"
import { cn } from "@/lib/utils"

type View = "list" | "shortcut" | "text"

export function ActionPicker({
  current,
  catalog,
  apps,
  resetLabel,
  canHold = false,
  onPick,
  children,
}: {
  current: ActionRef
  catalog: CatalogEntry[]
  apps: AppRef[]
  /** Shown when the control can go back to its default. */
  resetLabel?: string
  /** Whether the control has a release, so that keys can stay down. */
  canHold?: boolean
  onPick: (action: ActionValue | null) => void
  children: ReactNode
}) {
  const [open, setOpen] = useState(false)
  const [view, setView] = useState<View>("list")

  const pick = (action: ActionValue | null) => {
    setOpen(false)
    onPick(action)
  }

  const groups = new Map<string, CatalogEntry[]>()
  for (const entry of catalog) {
    if (HIDDEN_ACTIONS.has(String(entry.value))) continue
    groups.set(entry.category, [...(groups.get(entry.category) ?? []), entry])
  }

  return (
    <Popover
      open={open}
      onOpenChange={(next) => {
        setOpen(next)
        if (next) setView("list")
      }}
    >
      <PopoverTrigger asChild>{children}</PopoverTrigger>
      <PopoverContent align="end" className="w-80 p-0">
        {view === "list" && (
          <Command>
            <CommandInput placeholder="Rechercher une action" autoFocus />
            <CommandList className="max-h-80">
              <CommandEmpty>Aucune action trouvée</CommandEmpty>
              <CommandGroup>
                {resetLabel && (
                  <CommandItem onSelect={() => pick(null)}>
                    <RotateCcw />
                    {resetLabel}
                  </CommandItem>
                )}
                <CommandItem onSelect={() => setView("shortcut")}>
                  <Keyboard />
                  Raccourci clavier…
                </CommandItem>
                <CommandItem onSelect={() => setView("text")}>
                  <Type />
                  Saisir un texte…
                </CommandItem>
              </CommandGroup>
              {[...groups].map(([category, entries]) => (
                <CommandGroup
                  key={category}
                  heading={CATEGORIES[category] ?? category}
                >
                  {entries.map((entry) => (
                    <CommandItem
                      key={entry.label}
                      value={`${actionLabel(entry)} ${entry.label}`}
                      data-checked={sameAction(entry.value, current.value)}
                      onSelect={() => pick(entry.value)}
                    >
                      {actionLabel(entry)}
                    </CommandItem>
                  ))}
                </CommandGroup>
              ))}
              {apps.length > 0 && (
                <CommandGroup heading="Ouvrir une application récente">
                  {apps.map((app) => {
                    const name = appName(app.id, apps)
                    return (
                      <CommandItem
                        key={app.id}
                        value={`ouvrir ${name} ${app.id}`}
                        onSelect={() =>
                          pick({
                            OpenApplication: {
                              path: app.id,
                              display_name: name,
                            },
                          })
                        }
                      >
                        <AppWindow />
                        <span className="truncate">{name}</span>
                      </CommandItem>
                    )
                  })}
                </CommandGroup>
              )}
            </CommandList>
          </Command>
        )}
        {view === "shortcut" && (
          <ShortcutForm
            canHold={canHold}
            onBack={() => setView("list")}
            onPick={pick}
          />
        )}
        {view === "text" && (
          <TextForm onBack={() => setView("list")} onPick={pick} />
        )}
      </PopoverContent>
    </Popover>
  )
}

/** The button that shows the current action and opens the picker. */
export function PickerTrigger({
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

function FormHeader({ title, onBack }: { title: string; onBack: () => void }) {
  return (
    <div className="flex items-center gap-1">
      <Button
        type="button"
        variant="ghost"
        size="icon-sm"
        onClick={onBack}
        aria-label="Retour"
      >
        <ArrowLeft />
      </Button>
      <h3 className="text-sm font-medium">{title}</h3>
    </div>
  )
}

const focusOnMount = (node: HTMLElement | null) => node?.focus()

function ShortcutForm({
  canHold,
  onBack,
  onPick,
}: {
  canHold: boolean
  onBack: () => void
  onPick: (action: ActionValue) => void
}) {
  const [chord, setChord] = useState<Chord | null>(null)
  const [unsupported, setUnsupported] = useState(false)
  const [hold, setHold] = useState(false)
  const [recording, setRecording] = useState(false)
  const holdId = useId()

  // A program that uses the chord as its own shortcut would swallow it.
  useEffect(() => {
    if (!recording) return
    void attempt(api.claimKeys(true))
    return () => void attempt(api.claimKeys(false))
  }, [recording])

  const onKeyDown = (event: KeyboardEvent) => {
    // Escape keeps closing the popover.
    if (event.key === "Escape") return
    event.preventDefault()
    event.stopPropagation()
    // A key still down while the others are released is not a new chord.
    if (event.repeat) return
    const recorded = recordShortcut(event.nativeEvent)
    setUnsupported(recorded === null)
    if (recorded) setChord(recorded)
  }

  const modifiersOnly = chord !== null && chord.key === null
  const hint = unsupported
    ? "Cette touche ne peut pas être envoyée. Choisissez-en une autre."
    : modifiersOnly && !canHold
      ? "Ajoutez une touche : cette commande ne peut rien maintenir."
      : null

  return (
    <div className="space-y-3 p-3">
      <FormHeader title="Raccourci clavier" onBack={onBack} />
      <div
        role="textbox"
        aria-label="Raccourci à enregistrer"
        tabIndex={0}
        ref={focusOnMount}
        onFocus={() => setRecording(true)}
        onBlur={() => setRecording(false)}
        onKeyDown={onKeyDown}
        className="flex h-16 items-center justify-center rounded-lg border bg-input/30 text-sm outline-none focus:border-ring"
      >
        {chord ? (
          <kbd className="font-sans font-medium">
            {shortcutLabel(
              [...chord.modifiers, chord.key].filter(Boolean).join("+")
            )}
          </kbd>
        ) : (
          <span className="text-muted-foreground">Appuyez sur les touches</span>
        )}
      </div>
      {canHold && (
        <div className="flex items-center justify-between gap-4">
          <div className="flex items-center gap-1">
            <label htmlFor={holdId} className="text-sm">
              Maintenir avec le bouton
            </label>
            <Help about="Maintenir avec le bouton">
              Les touches restent enfoncées tant que vous appuyez sur le bouton
              de la souris. Sans cela, le raccourci part d’un coup. Ctrl ou Maj
              seuls sont toujours maintenus.
            </Help>
          </div>
          <Switch
            id={holdId}
            checked={hold || modifiersOnly}
            disabled={modifiersOnly}
            onCheckedChange={setHold}
          />
        </div>
      )}
      {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
      <Button
        className="w-full"
        disabled={!chord || (modifiersOnly && !canHold)}
        onClick={() => chord && onPick(shortcutAction(chord, hold))}
      >
        Attribuer
      </Button>
    </div>
  )
}

function TextForm({
  onBack,
  onPick,
}: {
  onBack: () => void
  onPick: (action: ActionValue) => void
}) {
  const [text, setText] = useState("")
  return (
    <form
      className="space-y-3 p-3"
      onSubmit={(event) => {
        event.preventDefault()
        if (text) onPick({ TypeText: text })
      }}
    >
      <FormHeader title="Saisir un texte" onBack={onBack} />
      <Input
        autoFocus
        aria-label="Texte à saisir"
        placeholder="Bien cordialement,"
        value={text}
        onChange={(event) => setText(event.target.value)}
      />
      <Button type="submit" className="w-full" disabled={!text}>
        Attribuer
      </Button>
    </form>
  )
}
