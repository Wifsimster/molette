import { Channel, invoke } from "@tauri-apps/api/core"
import type {
  ActionValue,
  AppState,
  AudioEndpoint,
  BatteryAlert,
  Camera,
  CameraControl,
  CatalogEntry,
  Direction,
  Dpi,
  Headset,
  Keyboard,
  KeyboardChange,
  KeyboardSettings,
  Microphone,
  Presenter,
  PresenterButton,
  HeadsetSettings,
  Hosts,
  ScrollSettings,
  Settings,
  WheelSettings,
} from "./types"

export const api = {
  state: () => invoke<AppState>("get_state"),
  catalog: () => invoke<CatalogEntry[]>("action_catalog"),
  render: (key: string, side: "front" | "buttons") =>
    invoke<string | null>("device_render", { key, side }),
  modelRender: (model: string) =>
    invoke<string | null>("model_render", { model }),

  readDpi: (key: string) => invoke<Dpi>("read_dpi", { key }),
  setDpi: (key: string, dpi: number) => invoke<void>("set_dpi", { key, dpi }),
  setDpiPresets: (key: string, presets: number[]) =>
    invoke<void>("set_dpi_presets", { key, presets }),

  readWheel: (key: string) => invoke<WheelSettings>("read_wheel", { key }),
  setWheel: (key: string, wheel: WheelSettings) =>
    invoke<void>("set_wheel", { key, wheel }),
  setScroll: (key: string, patch: Partial<ScrollSettings>) =>
    invoke<void>("set_scroll", { key, patch }),

  setBinding: (
    key: string,
    button: string,
    action: ActionValue | null,
    profile: string | null
  ) => invoke<void>("set_binding", { key, button, action, profile }),
  /** Keeps key presses from other programs while Molette is in front. */
  claimKeys: (claim: boolean) => invoke<void>("claim_keys", { claim }),
  setGestureMode: (key: string, button: string, enabled: boolean) =>
    invoke<void>("set_gesture_mode", { key, button, enabled }),
  setGesture: (
    key: string,
    button: string,
    direction: Direction,
    action: ActionValue
  ) => invoke<void>("set_gesture", { key, button, direction, action }),
  removeProfile: (key: string, profile: string) =>
    invoke<void>("remove_profile", { key, profile }),

  setName: (key: string, name: string) =>
    invoke<void>("set_device_name", { key, name }),
  setEnabled: (key: string, enabled: boolean) =>
    invoke<void>("set_device_enabled", { key, enabled }),
  readHosts: (key: string) => invoke<Hosts>("read_hosts", { key }),
  switchHost: (key: string, host: number) =>
    invoke<void>("switch_host", { key, host }),

  setSettings: (patch: Partial<Settings>) =>
    invoke<void>("set_settings", { patch }),
  tryBatteryAlert: () => invoke<void>("try_battery_alert"),
  batteryAlerts: () => invoke<BatteryAlert[]>("battery_alerts"),
  dismissBatteryAlerts: () => invoke<void>("dismiss_battery_alerts"),
  mcpConfig: () => invoke<string>("mcp_config"),
  /** The version ready to install, or null when this one is the latest. */
  checkUpdate: () => invoke<string | null>("check_update"),
  installUpdate: () => invoke<void>("install_update"),

  cameras: () => invoke<Camera[]>("list_cameras"),
  readCamera: (id: string) => invoke<CameraControl[]>("read_camera", { id }),
  setCamera: (camera: Camera, name: string, value: number, save: boolean) =>
    invoke<void>("set_camera", {
      id: camera.id,
      key: camera.key,
      name,
      value,
      save,
    }),
  resetCamera: (camera: Camera) =>
    invoke<void>("reset_camera", { id: camera.id, key: camera.key }),

  headsets: () => invoke<Headset[]>("list_headsets"),
  readHeadset: (id: string) => invoke<HeadsetSettings>("read_headset", { id }),
  setHeadsetSidetone: (id: string, level: number) =>
    invoke<void>("set_headset_sidetone", { id, level }),
  setHeadsetSleep: (id: string, minutes: number) =>
    invoke<void>("set_headset_sleep", { id, minutes }),

  microphones: () => invoke<Microphone[]>("list_microphones"),
  /** For devices without a catalogue model id. */
  namedRender: (name: string) =>
    invoke<string | null>("named_render", { name }),
  readAudio: (name: string) => invoke<AudioEndpoint[]>("read_audio", { name }),
  setVolume: (id: string, percent: number) =>
    invoke<void>("set_audio_volume", { id, percent }),
  setMuted: (id: string, muted: boolean) =>
    invoke<void>("set_audio_muted", { id, muted }),
  setDefault: (id: string) => invoke<void>("set_audio_default", { id }),
  /** Resolves once the microphone is no longer watched. */
  watchMicrophone: (id: string, onLevel: (level: number) => void) =>
    invoke<void>("watch_microphone", { id, onLevel: new Channel(onLevel) }),
  unwatchMicrophone: () => invoke<void>("unwatch_microphone"),

  presenters: () => invoke<Presenter[]>("list_presenters"),
  setPresenterButton: (button: PresenterButton, action: ActionValue | null) =>
    invoke<void>("set_presenter_button", { button, action }),
  setPresenterApp: (program: string, active: boolean) =>
    invoke<void>("set_presenter_app", { program, active }),

  keyboards: () => invoke<Keyboard[]>("list_keyboards"),
  readKeyboard: (id: string) =>
    invoke<KeyboardSettings>("read_keyboard", { id }),
  updateKeyboard: (id: string, change: KeyboardChange) =>
    invoke<void>("update_keyboard", { id, change }),
}
