import { useId } from "react"
import { usePressedKeys } from "@/hooks"
import type { Rgb } from "@/lib/types"
import { cn } from "@/lib/utils"

type Tone = "light" | "mist" | "navy"
/** Legend, width in key units, tone. An empty legend is a gap. */
type Key = [string, number, Tone?]

const TONES: Record<Tone, { side: string; top: string; ink: string }> = {
  light: { side: "#cfcdc7", top: "#ecebe6", ink: "#2f3347" },
  mist: { side: "#97a6ac", top: "#b7c5ca", ink: "#2f3347" },
  navy: { side: "#23263a", top: "#373b53", ink: "#eceff2" },
}

const letters = (keys: string): Key[] => [...keys].map((key) => [key, 1])

/** The F75 as sold in "Light Blue", row by row. */
const ROWS: Key[][] = [
  [
    ["Esc", 1, "navy"],
    ["", 1],
    ...["F1", "F2", "F3", "F4"].map((key): Key => [key, 1]),
    ["", 0.5],
    ...["F5", "F6", "F7", "F8"].map((key): Key => [key, 1, "mist"]),
    ["", 0.5],
    ...["F9", "F10", "F11", "F12"].map((key): Key => [key, 1]),
  ],
  [...letters("`1234567890-="), ["Backspace", 2, "mist"], ["Del", 1, "mist"]],
  [
    ["Tab", 1.5, "mist"],
    ...letters("QWERTYUIOP[]"),
    ["\\", 1.5],
    ["PgUp", 1, "mist"],
  ],
  [
    ["Caps", 1.75, "mist"],
    ...letters("ASDFGHJKL;'"),
    ["Enter", 2.25, "navy"],
    ["PgDn", 1, "mist"],
  ],
  [
    ["Shift", 2.25, "mist"],
    ...letters("ZXCVBNM,./"),
    ["Shift", 1.75, "mist"],
    ["↑", 1, "navy"],
    ["End", 1, "mist"],
  ],
  [
    ["Ctrl", 1.25, "mist"],
    ["Win", 1.25, "mist"],
    ["Alt", 1.25, "mist"],
    [" ", 6.25, "navy"],
    ["Fn", 1.25, "mist"],
    ["Ctrl", 1.25, "mist"],
    ["", 0.5],
    ["←", 1, "navy"],
    ["↓", 1, "navy"],
    ["→", 1, "navy"],
  ],
]

/** `KeyboardEvent.code` of each key above, in the same order. These name the
 * position of a key, whatever the layout Windows gives it. */
const CODES = [
  "Escape F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12",
  "Backquote Digit1 Digit2 Digit3 Digit4 Digit5 Digit6 Digit7 Digit8 Digit9 Digit0 Minus Equal Backspace Delete",
  "Tab KeyQ KeyW KeyE KeyR KeyT KeyY KeyU KeyI KeyO KeyP BracketLeft BracketRight Backslash PageUp",
  "CapsLock KeyA KeyS KeyD KeyF KeyG KeyH KeyJ KeyK KeyL Semicolon Quote Enter PageDown",
  "ShiftLeft KeyZ KeyX KeyC KeyV KeyB KeyN KeyM Comma Period Slash ShiftRight ArrowUp End",
  // The keyboard handles Fn itself: Windows never hears of it.
  "ControlLeft MetaLeft AltLeft Space Fn ControlRight ArrowLeft ArrowDown ArrowRight",
].flatMap((row) => row.split(" "))

const KNOB = ["AudioVolumeUp", "AudioVolumeDown", "AudioVolumeMute"]

const UNIT = 40
const PAD = 16
/** The function row stands a little apart. */
const FIRST_GAP = 8
const WIDTH = 16 * UNIT + 2 * PAD
const HEIGHT = 6 * UNIT + FIRST_GAP + 2 * PAD

const rowTop = (row: number) => PAD + row * UNIT + (row > 0 ? FIRST_GAP : 0)

const KEYS = ROWS.flatMap((row, index) => {
  let x = PAD
  return row.flatMap(([legend, units, tone = "light"]) => {
    const key = { legend, tone, x, y: rowTop(index), width: units * UNIT }
    x += key.width
    return legend === "" ? [] : [key]
  })
}).map((key, index) => ({ ...key, code: CODES[index] ?? "" }))

const css = (color: Rgb) => `rgb(${color.join(" ")})`

/** The keyboard, drawn, with its backlight shining between the keys. */
export function KeyboardRender({
  name,
  colors,
  intensity,
}: {
  name: string
  /** Backlight colours from left to right. */
  colors: Rgb[]
  /** 0 to 1. */
  intensity: number
}) {
  const id = useId()
  const pressed = usePressedKeys()
  const turning = KNOB.some((code) => pressed.has(code))
  const knob = { x: WIDTH - PAD - UNIT / 2, y: PAD + UNIT / 2 }
  return (
    <svg
      role="img"
      aria-label={name}
      viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
      className="w-full overflow-visible"
    >
      <defs>
        <linearGradient id={`${id}-light`}>
          {colors.map((color, index) => (
            <stop
              key={index}
              offset={colors.length > 1 ? index / (colors.length - 1) : 0}
              stopColor={css(color)}
            />
          ))}
        </linearGradient>
        <linearGradient id={`${id}-case`} x2="0" y2="1">
          <stop stopColor="#e6e4de" />
          <stop offset="1" stopColor="#c4c2bc" />
        </linearGradient>
        <linearGradient id={`${id}-knob`} x2="1" y2="1">
          <stop stopColor="#f4f4f5" />
          <stop offset="1" stopColor="#8f9196" />
        </linearGradient>
        <filter id={`${id}-blur`} x="-10%" y="-20%" width="120%" height="140%">
          <feGaussianBlur stdDeviation="14" />
        </filter>
      </defs>
      <rect
        width={WIDTH}
        height={HEIGHT}
        rx="16"
        fill={`url(#${id}-light)`}
        filter={`url(#${id}-blur)`}
        opacity={intensity * 0.45}
        className="transition-opacity duration-300"
      />
      <rect width={WIDTH} height={HEIGHT} rx="16" fill={`url(#${id}-case)`} />
      <rect
        x={PAD - 4}
        y={PAD - 4}
        width={WIDTH - 2 * PAD + 8}
        height={HEIGHT - 2 * PAD + 8}
        rx="8"
        fill="#4b4d55"
      />
      <rect
        x={PAD - 4}
        y={PAD - 4}
        width={WIDTH - 2 * PAD + 8}
        height={HEIGHT - 2 * PAD + 8}
        rx="8"
        fill={`url(#${id}-light)`}
        opacity={intensity}
        className="transition-opacity duration-300"
      />
      {KEYS.map(({ legend, tone, code, x, y, width }) => {
        const { side, top, ink } = TONES[tone]
        const down = pressed.has(code)
        return (
          <g key={code} data-code={code} transform={`translate(${x} ${y})`}>
            <rect
              x="1.5"
              y="1.5"
              width={width - 3}
              height={UNIT - 3}
              rx="5"
              fill={side}
            />
            {/* Down at once, up slowly: a quick tap must still be seen. */}
            <g
              className={cn(
                "transition-[translate] ease-out",
                down ? "translate-y-[3px] duration-0" : "duration-200"
              )}
            >
              <rect
                x="5"
                y="3"
                width={width - 10}
                height={UNIT - 11}
                rx="4"
                fill={down ? "var(--success)" : top}
                className={cn(
                  "transition-[fill]",
                  down ? "duration-0" : "duration-500"
                )}
              />
              <text
                x="9"
                y="15"
                fontSize={legend.length > 1 ? 8 : 10}
                fontWeight="600"
                fill={down ? "#0a0a0a" : ink}
              >
                {legend}
              </text>
            </g>
          </g>
        )
      })}
      <circle cx={knob.x} cy={knob.y} r="17" fill={`url(#${id}-knob)`} />
      <circle
        cx={knob.x}
        cy={knob.y}
        r="13"
        fill={turning ? "var(--success)" : "#d9dadd"}
        className={cn("transition-[fill]", turning ? "duration-0" : "duration-500")}
      />
    </svg>
  )
}
