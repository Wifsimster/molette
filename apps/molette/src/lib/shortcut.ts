import type { ActionValue } from "./types"

/** Named keys, from `KeyboardEvent.key` to the agent's spelling. */
const NAMED: Record<string, string> = {
  Enter: "Enter",
  Backspace: "Backspace",
  Tab: "Tab",
  " ": "Space",
  PrintScreen: "PrintScreen",
  Insert: "Insert",
  Home: "Home",
  PageUp: "PageUp",
  Delete: "Delete",
  End: "End",
  PageDown: "PageDown",
  ArrowRight: "Right",
  ArrowLeft: "Left",
  ArrowDown: "Down",
  ArrowUp: "Up",
}

const MODIFIERS = new Set(["Control", "Shift", "Alt", "Meta", "AltGraph"])
const SYMBOLS = "-=[]\\;'`,./"
/** What Shift makes of them on a US keyboard, in the same order. */
const SHIFTED = '_+{}|:"~<>?'
const SYMBOL_CODES = [
  "Minus",
  "Equal",
  "BracketLeft",
  "BracketRight",
  "Backslash",
  "Semicolon",
  "Quote",
  "Backquote",
  "Comma",
  "Period",
  "Slash",
]

type KeyPress = Pick<
  KeyboardEvent,
  "key" | "code" | "ctrlKey" | "shiftKey" | "altKey" | "metaKey"
>

/** A recorded chord. `key` is null while only modifiers are held. */
export interface Chord {
  modifiers: string[]
  key: string | null
}

/**
 * The agent has no chord without an ordinary key. Holding modifiers alone
 * therefore taps F20 once as the hold starts: a key no keyboard has and
 * hardly any application listens to.
 */
const SILENT_KEY = "F20"

/**
 * Reads the chord behind a key press, or null for a key the agent cannot send.
 *
 * Letters follow the active layout, so an AZERTY `A` records as `A`. Digits
 * follow the physical key, because AZERTY types them with Shift.
 */
export function recordShortcut(event: KeyPress): Chord | null {
  const modifiers = [
    event.metaKey && "Super",
    event.ctrlKey && "Ctrl",
    event.altKey && "Alt",
    event.shiftKey && "Shift",
  ].filter((name) => name !== false)
  if (MODIFIERS.has(event.key)) return { modifiers, key: null }
  const key = keyName(event)
  return key ? { modifiers, key } : null
}

/** The action for a chord, tapped or held as long as the button is. */
export function shortcutAction(
  { modifiers, key }: Chord,
  hold: boolean
): ActionValue {
  const combo = [...modifiers, key ?? SILENT_KEY].join("+")
  if (key === null) return { TapKeyHoldingModifiers: combo }
  return hold ? { HoldShortcut: combo } : { CustomShortcut: combo }
}

/** The modifiers of a hold that only exists for them, or null. */
export function heldModifiers(combo: string): string | null {
  const suffix = `+${SILENT_KEY}`
  return combo.endsWith(suffix) ? combo.slice(0, -suffix.length) : null
}

function keyName({ key, code }: KeyPress): string | null {
  const digit = /^(?:Digit|Numpad)(\d)$/.exec(code)
  if (digit?.[1] && !/^[a-z]$/i.test(key)) return digit[1]
  if (NAMED[key]) return NAMED[key]
  if (/^F([1-9]|1\d|20)$/.test(key)) return key
  if (/^[a-z]$/i.test(key)) return key.toUpperCase()
  // Ctrl can turn the letter into a control character.
  const letter = /^Key([A-Z])$/.exec(code)
  if (letter?.[1] && key.charCodeAt(0) < 32) return letter[1]
  if (key.length === 1 && SYMBOLS.includes(key)) return key
  // Elsewhere these sit on other keys: only the US position is certain.
  const shifted = key.length === 1 ? SHIFTED.indexOf(key) : -1
  if (shifted >= 0 && code === SYMBOL_CODES[shifted])
    return SYMBOLS[shifted] ?? null
  return null
}
