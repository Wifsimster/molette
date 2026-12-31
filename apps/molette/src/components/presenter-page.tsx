import { X } from "lucide-react"
import { ActionPicker, PickerTrigger } from "@/components/action-picker"
import { PageHeader } from "@/components/page-header"
import { Row, Section } from "@/components/row"
import { Button } from "@/components/ui/button"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { attempt } from "@/hooks"
import { api } from "@/lib/api"
import { actionLabel } from "@/lib/labels"
import { appChoices, programName } from "@/lib/presenter"
import type {
  AppRef,
  CatalogEntry,
  Presenter,
  PresenterButton,
} from "@/lib/types"

/** What is printed on each button, and the key it types by itself. */
const BUTTONS: Record<PresenterButton, [string, string]> = {
  screen: ["Bouton ▭", "Tab"],
  up: ["Bouton ∧", "Flèche haut"],
  down: ["Bouton ∨", "Flèche bas"],
  volume_up: ["Volume +", "Augmenter le volume"],
  volume_down: ["Volume −", "Baisser le volume"],
}

const isVolume = (id: PresenterButton) => id.startsWith("volume")

export function PresenterPage({
  presenter,
  catalog,
  apps,
}: {
  presenter: Presenter
  catalog: CatalogEntry[]
  apps: AppRef[]
}) {
  const { buttons, online } = presenter
  const front = buttons.filter((button) => !isVolume(button.id))
  const rebound = front.some((button) => button.action)
  const row = (button: Presenter["buttons"][number]) => (
    <ButtonRow
      key={button.id}
      button={button}
      catalog={catalog}
      apps={apps}
    />
  )

  return (
    <div className="max-w-3xl">
      <PageHeader
        title={presenter.name}
        detail={online ? "Récepteur USB" : "Récepteur débranché"}
      />
      <div className="grid grid-cols-[14rem_minmax(0,1fr)] items-start gap-10 pt-6">
        <RemoteRender name={presenter.name} />
        <div className="space-y-8">
          <Section
            title="Boutons de face"
            help="La télécommande envoie les mêmes touches qu’un clavier, et Windows ne permet pas de les distinguer à temps. Ces boutons ne changent donc de rôle que dans les applications choisies plus bas. Là, Tab et les flèches haut et bas de votre clavier changent aussi, tant que le récepteur est branché."
          >
            {front.map(row)}
          </Section>
          <Applications
            chosen={presenter.apps}
            recent={apps}
            missing={rebound && presenter.apps.length === 0}
          />
          <Section
            title="Volume"
            help="Molette reconnaît ces deux boutons : ils changent de rôle dans toutes les applications, sans toucher au volume de votre clavier."
          >
            {buttons.filter((button) => isVolume(button.id)).map(row)}
          </Section>
        </div>
      </div>
    </div>
  )
}

function ButtonRow({
  button: { id, action },
  catalog,
  apps,
}: {
  button: Presenter["buttons"][number]
  catalog: CatalogEntry[]
  apps: AppRef[]
}) {
  const [label, own] = BUTTONS[id]
  return (
    <Row label={label}>
      <ActionPicker
        current={action ?? { value: "None", label: "" }}
        catalog={catalog}
        apps={apps}
        resetLabel={action ? `Rôle d’origine : ${own}` : undefined}
        onPick={(next) => void attempt(api.setPresenterButton(id, next))}
      >
        <PickerTrigger
          label={action ? actionLabel(action) : own}
          muted={!action}
        />
      </ActionPicker>
    </Row>
  )
}

function Applications({
  chosen,
  recent,
  missing,
}: {
  chosen: string[]
  recent: AppRef[]
  /** Whether the bindings above wait for an application. */
  missing: boolean
}) {
  const choices = appChoices(chosen, recent)
  return (
    <Section title="Boutons de face actifs dans">
      {chosen.map((id) => {
        const name = programName(id, recent)
        return (
          <Row key={id} label={name}>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={`Retirer ${name}`}
              onClick={() => void attempt(api.setPresenterApp(id, false))}
            >
              <X />
            </Button>
          </Row>
        )
      })}
      <div className="py-3">
        <Select
          value=""
          onValueChange={(id) => void attempt(api.setPresenterApp(id, true))}
        >
          <SelectTrigger aria-label="Ajouter une application" className="w-full">
            <SelectValue placeholder="Ajouter une application" />
          </SelectTrigger>
          <SelectContent>
            {choices.map((app) => (
              <SelectItem key={app.id} value={app.id}>
                {app.name}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        <p className="mt-2 text-xs text-muted-foreground">
          {missing
            ? "Ajoutez une application : d’ici là, ces boutons gardent leur rôle d’origine."
            : "Une application absente de la liste y apparaît après avoir été ouverte."}
        </p>
      </div>
    </Section>
  )
}

/** Drawn here: Molette ships no picture of this maker's. */
function RemoteRender({ name }: { name: string }) {
  return (
    <div className="flex min-h-72 items-center justify-center bg-radial from-foreground/20 to-transparent to-70%">
      <svg
        role="img"
        aria-label={name}
        viewBox="0 0 90 260"
        className="h-72 animate-in duration-300 fade-in-0"
        fill="none"
        strokeLinecap="round"
        strokeLinejoin="round"
      >
        <rect x="22" y="6" width="46" height="248" rx="21" fill="#3a3f45" />
        <rect x="24" y="8" width="42" height="244" rx="19" fill="#1d2023" />
        <rect x="19" y="56" width="4" height="34" rx="2" fill="#4a5158" />
        <g fill="#2a2e32" stroke="#4a5158">
          <circle cx="45" cy="36" r="12" />
          <circle cx="45" cy="68" r="14" />
          <circle cx="45" cy="104" r="14" />
        </g>
        <g stroke="#a3afb8" strokeWidth="2">
          <rect x="40" y="32.5" width="10" height="7" rx="1" />
          <path d="M39 71l6-6 6 6M39 101l6 6 6-6" />
        </g>
        <circle cx="45" cy="136" r="11" fill="#7d1f24" stroke="#a5383e" />
      </svg>
    </div>
  )
}
