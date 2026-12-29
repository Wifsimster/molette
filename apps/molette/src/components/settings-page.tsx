import { useState } from "react"
import { toast } from "sonner"
import { Logo } from "@/components/logo"
import { PageHeader } from "@/components/page-header"
import {
  BatteryAlerts,
  type BatteryDevice,
} from "@/components/battery-alerts"
import { Row, Section, SwitchRow } from "@/components/row"
import { Button } from "@/components/ui/button"
import { attempt } from "@/hooks"
import { api } from "@/lib/api"
import type { AppState, LinkStatus, Settings } from "@/lib/types"

const LINK: Record<LinkStatus, string> = {
  connecting: "Connexion…",
  connected: "Actif",
  unreachable: "Arrêté",
  agentOlder: "Version trop ancienne",
  agentNewer: "Version trop récente",
}

type Toggle = {
  [K in keyof Settings]: Settings[K] extends boolean ? K : never
}[keyof Settings]

const SWITCHES: [Toggle, string, string?][] = [
  [
    "launchAtLogin",
    "Lancer au démarrage",
    "Le service d’arrière-plan démarre avec Windows, pour que vos réglages s’appliquent dès l’ouverture de session.",
  ],
  ["showInTray", "Icône dans la zone de notification"],
  ["lockKeyNotifications", "Afficher Verr. Maj et Verr. Num"],
  [
    "captureMouseEvents",
    "Personnaliser les boutons",
    "Interrupteur général. Quand c’est désactivé, Windows reçoit les clics tels quels et aucune attribution ne s’applique.",
  ],
  [
    "autoInstallUpdates",
    "Mises à jour automatiques",
    "Molette cherche une nouvelle version sur GitHub toutes les 15 minutes, puis l’installe quand sa fenêtre est fermée. C’est son seul accès à Internet.",
  ],
]

async function copyMcpConfig() {
  await navigator.clipboard.writeText(await api.mcpConfig())
  toast.success("Configuration copiée")
}

export function SettingsPage({
  state,
  batteries,
}: {
  state: AppState
  batteries: BatteryDevice[]
}) {
  return (
    <div className="max-w-2xl">
      <PageHeader title="Réglages" />
      <div className="space-y-8 pt-6">
        <Section title="Général">
          {SWITCHES.map(([key, label, help]) => (
            <SwitchRow
              key={key}
              label={label}
              help={help}
              checked={state.settings[key]}
              onChange={(value) =>
                void attempt(api.setSettings({ [key]: value }))
              }
            />
          ))}
        </Section>
        <BatteryAlerts settings={state.settings} devices={batteries} />
        <Section title="Assistants IA">
          <Row
            label="Serveur MCP"
            help="Permet à un assistant comme Claude de lire et de changer les réglages de vos appareils. Collez cette configuration dans la sienne : il lancera Molette lui-même, sur ce PC. Rien n’est ouvert sur le réseau."
          >
            <Button
              variant="outline"
              size="sm"
              onClick={() => void attempt(copyMcpConfig())}
            >
              Copier la configuration
            </Button>
          </Row>
        </Section>
        <Section title="À propos">
          <Row
            label="Service d’arrière-plan"
            help="Un petit programme, molette-agent, qui parle à votre souris et applique vos réglages, même quand Molette est fermée. « Actif » est l’état normal."
          >
            <span className="text-sm text-muted-foreground">
              {LINK[state.link]}
            </span>
          </Row>
          <UpdateRow ready={state.update} />
          <Row
            label={`Molette ${state.version}`}
            hint="Logiciel libre sous licence MIT, sans lien avec Logitech"
          >
            <Logo className="size-9" />
          </Row>
        </Section>
      </div>
    </div>
  )
}

function UpdateRow({ ready }: { ready: string | null }) {
  const [checking, setChecking] = useState(false)
  const [latest, setLatest] = useState(false)

  const check = async () => {
    setChecking(true)
    setLatest(false)
    await attempt(
      api.checkUpdate().then((version) => setLatest(version === null))
    )
    setChecking(false)
  }

  const hint = ready
    ? `Molette ${ready} est prêt. Il s’installe à la fermeture de la fenêtre.`
    : latest
      ? "Vous avez la dernière version"
      : undefined

  return (
    <Row label="Mise à jour" hint={hint}>
      <Button
        variant="outline"
        size="sm"
        disabled={checking}
        onClick={() => void check()}
      >
        {checking ? "Recherche…" : "Rechercher"}
      </Button>
    </Row>
  )
}
