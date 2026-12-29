import { Logo } from "@/components/logo"
import { PageHeader } from "@/components/page-header"
import { Row, Section, SwitchRow } from "@/components/row"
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

const SWITCHES: [keyof Settings, string, string?][] = [
  [
    "launchAtLogin",
    "Lancer au démarrage",
    "Le service d’arrière-plan démarre avec Windows, pour que vos réglages s’appliquent dès l’ouverture de session.",
  ],
  ["showInTray", "Icône dans la zone de notification"],
  ["lowBatteryNotifications", "Prévenir quand une batterie est faible"],
  ["lockKeyNotifications", "Afficher Verr. Maj et Verr. Num"],
  [
    "captureMouseEvents",
    "Personnaliser les boutons",
    "Interrupteur général. Quand c’est désactivé, Windows reçoit les clics tels quels et aucune attribution ne s’applique.",
  ],
  [
    "autoDownloadAssets",
    "Télécharger les images des appareils",
    "L’image de chaque modèle est téléchargée une fois depuis le catalogue d’OpenLogi. C’est le seul accès à Internet de Molette.",
  ],
]

export function SettingsPage({ state }: { state: AppState }) {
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
        <Section title="À propos">
          <Row
            label="Service d’arrière-plan"
            help="Un petit programme, openlogi-agent, qui parle à votre souris et applique vos réglages, même quand Molette est fermée. « Actif » est l’état normal."
          >
            <span className="text-sm text-muted-foreground">
              {[LINK[state.link], state.agentVersion]
                .filter(Boolean)
                .join(" · ")}
            </span>
          </Row>
          <Row
            label="Molette 0.1.0"
            hint="Interface indépendante basée sur OpenLogi (MIT / Apache 2.0), sans lien avec Logitech ni AprilNEA"
          >
            <Logo className="size-9" />
          </Row>
        </Section>
      </div>
    </div>
  )
}
