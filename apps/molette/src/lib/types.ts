/** The web view's side of `src-tauri/src/view.rs`. */

export type LinkStatus =
  | "connecting"
  | "connected"
  | "unreachable"
  | "agentOlder"
  | "agentNewer"

/** An action as serde writes it: `"Copy"` or `{ CustomShortcut: "Ctrl+C" }`. */
export type ActionValue = string | { [variant: string]: unknown }

export interface ActionRef {
  value: ActionValue
  /** English label, for actions without a translation. */
  label: string
}

export interface CatalogEntry extends ActionRef {
  category: string
}

export type Direction = "Up" | "Down" | "Left" | "Right" | "Click"

export type Binding =
  | { kind: "single"; action: ActionRef }
  | { kind: "gesture"; directions: Record<Direction, ActionRef> }
  | { kind: "advanced"; action: ActionRef }

export interface ButtonInfo {
  id: string
  gestureCapable: boolean
  isDefault: boolean
  binding: Binding
}

export interface Hotspot {
  x: number
  y: number
  buttons: string[]
}

export interface Battery {
  percentage: number | null
  level: "Critical" | "Low" | "Good" | "Full" | "Unknown"
  status: string
}

export interface Profile {
  app: string
  overrides: Record<string, ActionRef>
}

export interface Capabilities {
  pointer: boolean
  scroll_inversion: boolean
  hires_wheel: boolean
  thumbwheel: boolean
  easy_switch: boolean
}

export interface ScrollSettings {
  invert: boolean
  highResolution: boolean | null
  smoothWheel: boolean
  thumbwheelSensitivity: number
}

export interface Device {
  key: string
  name: string
  modelName: string
  kind: string
  online: boolean
  enabled: boolean
  settingsRevision: number
  connection: string | null
  battery: Battery | null
  capabilities: Capabilities
  hotspots: Hotspot[]
  buttons: ButtonInfo[]
  profiles: Profile[]
  dpiPresets: number[]
  scroll: ScrollSettings
}

export interface AppRef {
  id: string
  name: string
}

export interface Settings {
  launchAtLogin: boolean
  showInTray: boolean
  lowBatteryNotifications: boolean
  /** In percent. */
  lowBatteryThreshold: number
  /** Announce a battery again every day until it is charged. */
  lowBatteryReminder: boolean
  /** Announce a battery that is full and still on its cable. */
  fullBatteryNotifications: boolean
  /** Ids of the devices that are never announced, low or full. */
  lowBatteryMuted: string[]
  lockKeyNotifications: boolean
  captureMouseEvents: boolean
  autoInstallUpdates: boolean
}

export interface AppState {
  link: LinkStatus
  version: string
  /** A downloaded update, waiting to be installed. */
  update: string | null
  hookInstalled: boolean
  scanning: boolean
  configError: string | null
  devices: Device[]
  recentApps: AppRef[]
  settings: Settings
}

export interface Dpi {
  current: number
  min: number
  max: number
  step: number
}

export interface WheelSettings {
  ratchet: boolean
  /** `null`: the wheel never releases by itself. */
  threshold: number | null
  torque: number | null
}

export interface HostSlot {
  index: number
  paired: boolean
  name: string | null
}

export interface Hosts {
  current: number | null
  slots: HostSlot[]
}

export interface Camera {
  id: string
  key: string
  name: string
  model: string
  maxResolution: [number, number] | null
  maxFps: number | null
}

export interface CameraControl {
  name: string
  min: number
  max: number
  default: number
  value: number
  auto: { name: string; on: boolean } | null
}

export interface Headset {
  id: string
  name: string
  /** Its id in the image cache. */
  model: string
  battery: HeadsetBattery | null
  bluetooth: boolean
  /** Whether it is switched on, and connected. */
  online: boolean
}

/** Over Bluetooth, `charging` is always false: the device does not tell. */
export interface HeadsetBattery {
  percentage: number
  charging: boolean
}

/** A setting the model lacks is null. */
export interface HeadsetSettings {
  sidetone: number | null
  sleepMinutes: number | null
}

export type PresenterButton = 
  | "screen"
  | "up"
  | "down"
  | "volume_up"
  | "volume_down"

/** A presentation remote, whose receiver types like a keyboard. */
export interface Presenter {
  id: string
  name: string
  /** Whether the receiver is plugged in. */
  online: boolean
  /** An action is null while the button keeps its own key. */
  buttons: { id: PresenterButton; action: ActionRef | null }[]
  /** The applications the front buttons are rebound in. */
  apps: string[]
}

export interface Microphone {
  id: string
  name: string
  bluetooth: boolean
  /** A paired microphone stays listed once it left. */
  online: boolean
  battery: HeadsetBattery | null
}

/** The sound going to a device, or coming from it. */
export interface AudioEndpoint {
  id: string
  flow: "output" | "input"
  /** In percent. */
  volume: number
  muted: boolean
  default: boolean
}

export interface Keyboard {
  id: string
  name: string
  /** False once it has fallen asleep; `battery` is then the last one read. */
  online: boolean
  /** The percentage is unknown while the cable is in. */
  battery: { percentage: number | null; charging: boolean }
}

export type Rgb = [number, number, number]

/** An option the current effect does not have is null. */
export interface KeyboardSettings {
  /** 0 when the lighting is off. */
  effect: number
  brightness: number | null
  speed: number | null
  /** An index into `palette`, or its length for all colours at once. */
  color: number | null
  palette: Rgb[]
  sleepSeconds: number
  /** Windows, Android, macOS. This one and the next are null when unknown. */
  system: number | null
  winLock: number | null
  /** Volume, lighting. */
  knob: number | null
  /** In milliseconds, less one. */
  response: number | null
  /** Off, lit, breathing, static. */
  sideLight: number | null
}

export type KeyboardChange = Partial<Omit<KeyboardSettings, "palette">>

/** A battery to charge or to unplug, as the alert window shows it. */
export interface BatteryAlert {
  name: string
  /** Null for a device that only knows a rough level. */
  percentage: number | null
  full: boolean
}

export interface AppError {
  code: string
  message: string
}
