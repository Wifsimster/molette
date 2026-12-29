import { heldModifiers } from "./shortcut"
import type { ActionRef, ActionValue, AppError, Direction } from "./types"

/** Wording follows Windows' own names where the action catalogue keeps macOS ones. */
const ACTIONS: Record<string, string> = {
  None: "Ne rien faire",
  LeftClick: "Clic gauche",
  RightClick: "Clic droit",
  MiddleClick: "Clic du milieu",
  MouseBack: "Précédent",
  MouseForward: "Suivant",
  GShift: "G-Shift (maintenir)",
  Copy: "Copier",
  Paste: "Coller",
  Cut: "Couper",
  Undo: "Annuler",
  Redo: "Rétablir",
  SelectAll: "Tout sélectionner",
  Find: "Rechercher",
  Save: "Enregistrer",
  BrowserBack: "Page précédente",
  BrowserForward: "Page suivante",
  NewTab: "Nouvel onglet",
  CloseTab: "Fermer l’onglet",
  ReopenTab: "Rouvrir l’onglet",
  NextTab: "Onglet suivant",
  PrevTab: "Onglet précédent",
  ReloadPage: "Recharger la page",
  MissionControl: "Vue des tâches",
  AppExpose: "Fenêtres de l’application",
  PreviousDesktop: "Bureau précédent",
  NextDesktop: "Bureau suivant",
  ShowDesktop: "Afficher le bureau",
  LaunchpadShow: "Menu Démarrer",
  LockScreen: "Verrouiller la session",
  Screenshot: "Capture d’écran",
  CaptureRegion: "Capturer une zone",
  Sleep: "Mettre en veille",
  ShowActionsRing: "Anneau d’actions",
  PlayPause: "Lecture / pause",
  NextTrack: "Piste suivante",
  PrevTrack: "Piste précédente",
  VolumeUp: "Augmenter le volume",
  VolumeDown: "Baisser le volume",
  MuteVolume: "Couper le son",
  CycleDpiPresets: "Changer de DPI",
  NextDpiPreset: "DPI suivant",
  PreviousDpiPreset: "DPI précédent",
  DpiShift: "DPI temporaire (maintenir)",
  ToggleSmartShift: "Basculer roue libre / crantée",
  TogglePrecisionMode: "Mode précision",
  ScrollUp: "Défiler vers le haut",
  ScrollDown: "Défiler vers le bas",
  HorizontalScrollLeft: "Défiler vers la gauche",
  HorizontalScrollRight: "Défiler vers la droite",
}

export const CATEGORIES: Record<string, string> = {
  Mouse: "Souris",
  Editing: "Édition",
  Browser: "Navigateur",
  Navigation: "Fenêtres",
  System: "Système",
  Media: "Multimédia",
  Dpi: "Pointeur",
  DPI: "Pointeur",
  Scroll: "Défilement",
}

/** Catalog entries for hardware other than a mouse. */
export const HIDDEN_ACTIONS = new Set([
  "PreviousKeypadPage",
  "NextKeypadPage",
])

const BUTTONS: Record<string, string> = {
  LeftClick: "Clic gauche",
  RightClick: "Clic droit",
  MiddleClick: "Clic de la molette",
  Back: "Bouton précédent",
  Forward: "Bouton suivant",
  DpiToggle: "Bouton du dessus",
  Thumbwheel: "Appui molette latérale",
  ThumbwheelScrollUp: "Molette latérale, vers l’avant",
  ThumbwheelScrollDown: "Molette latérale, vers l’arrière",
  GestureButton: "Bouton du pouce",
  HapticPanel: "Panneau haptique",
  WheelTiltLeft: "Molette inclinée à gauche",
  WheelTiltRight: "Molette inclinée à droite",
}

export const DIRECTIONS: [Direction, string][] = [
  ["Click", "Appui simple"],
  ["Up", "Glisser vers le haut"],
  ["Down", "Glisser vers le bas"],
  ["Left", "Glisser vers la gauche"],
  ["Right", "Glisser vers la droite"],
]

const CAMERA_CONTROLS: Record<string, string> = {
  zoom: "Zoom",
  pan: "Cadrage horizontal",
  tilt: "Cadrage vertical",
  focus: "Mise au point",
  exposure: "Exposition",
  power_line_frequency: "Anti-scintillement",
  low_light_compensation: "Compensation de faible lumière",
  brightness: "Luminosité",
  contrast: "Contraste",
  saturation: "Saturation",
  sharpness: "Netteté",
  gain: "Gain",
  backlight_compensation: "Contre-jour",
  white_balance: "Balance des blancs",
  tint: "Teinte",
}

const ERRORS: Record<string, string> = {
  agent_unavailable: "Le service d’arrière-plan ne répond pas",
  device_not_found: "L’appareil ne répond pas. Bougez-le pour le réveiller",
  unsupported: "L’appareil ne prend pas en charge ce réglage",
  device_error: "L’appareil a refusé ce réglage",
  config_conflict: "La configuration a changé entre-temps. Réessayez",
  config_error: "La configuration n’a pas pu être enregistrée",
  invalid_value: "Valeur non valide",
  alert_error: "L’alerte n’a pas pu s’afficher",
  update_error: "La recherche a échoué. Vérifiez votre connexion à Internet",
  not_installed: "Cette copie de Molette ne vient pas de l’installateur",
}

export function buttonLabel(id: string): string {
  return BUTTONS[id] ?? id
}

export function cameraControlLabel(name: string): string {
  return CAMERA_CONTROLS[name] ?? name
}

/** Splits a tagged action such as `{ CustomShortcut: "Ctrl+C" }`. */
export function actionPayload(value: ActionValue): [string, unknown] {
  if (typeof value === "string") return [value, undefined]
  return Object.entries(value)[0] ?? ["None", undefined]
}

export function shortcutLabel(combo: string): string {
  return combo
    .split("+")
    .map((key) => (key === "Super" ? "Win" : key === "Shift" ? "Maj" : key))
    .join(" + ")
}

export function actionLabel({ value, label }: ActionRef): string {
  const [variant, payload] = actionPayload(value)
  if (payload === undefined) return ACTIONS[variant] ?? label
  switch (variant) {
    case "CustomShortcut":
      return shortcutLabel(String(payload))
    case "HoldShortcut":
      return `Maintenir ${shortcutLabel(String(payload))}`
    case "TapKeyHoldingModifiers": {
      const combo = String(payload)
      const modifiers = heldModifiers(combo)
      return modifiers
        ? `Maintenir ${shortcutLabel(modifiers)}`
        : `${shortcutLabel(combo)}, modificateurs maintenus`
    }
    case "TypeText":
      return `Saisir « ${String(payload)} »`
    case "RunShellCommand":
      return "Exécuter une commande"
    case "OpenApplication":
      return `Ouvrir ${(payload as { display_name: string }).display_name}`
    case "SetDpiPreset":
      return `DPI enregistré ${Number(payload) + 1}`
    default:
      return label
  }
}

export function sameAction(a: ActionValue, b: ActionValue): boolean {
  return JSON.stringify(a) === JSON.stringify(b)
}

export function errorText(error: unknown): string {
  if (typeof error === "object" && error !== null && "code" in error) {
    const { code, message } = error as AppError
    return ERRORS[code] ?? message
  }
  return String(error)
}

/** A readable name for a profile key: Windows keys are executable paths. */
export function appName(id: string, known: { id: string; name: string }[]) {
  const match = known.find((app) => app.id === id)
  if (match && match.name !== id) return match.name
  const file = id.replace(/^exe:/, "").split(/[\\/]/).pop() ?? id
  const stem = file.replace(/\.exe$/i, "")
  return stem.charAt(0).toUpperCase() + stem.slice(1)
}
