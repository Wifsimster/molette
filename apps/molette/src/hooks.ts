import { listen } from "@tauri-apps/api/event"
import { useCallback, useEffect, useRef, useState } from "react"
import { toast } from "sonner"
import { api } from "@/lib/api"
import { errorText } from "@/lib/labels"
import type { AppState } from "@/lib/types"

/** The app state, refreshed whenever the agent or the config changes. */
export function useAppState(): AppState | null {
  const [state, setState] = useState<AppState | null>(null)

  useEffect(() => {
    let disposed = false
    let latest = 0
    const refresh = async () => {
      const request = ++latest
      const next = await api.state()
      if (!disposed && request === latest) setState(next)
    }
    const run = () => void refresh().catch((e) => toast.error(errorText(e)))
    const unlisten = listen("state-changed", run)
    // OpenLogi may have edited the shared config while this window was hidden.
    window.addEventListener("focus", run)
    // Read after subscribing, so no change falls in between.
    void unlisten.then(run)
    return () => {
      disposed = true
      window.removeEventListener("focus", run)
      void unlisten.then((stop) => stop())
    }
  }, [])

  return state
}

/** Runs an action and reports a failure; resolves to whether it succeeded. */
export async function attempt(work: Promise<unknown>): Promise<boolean> {
  try {
    await work
    return true
  } catch (error) {
    toast.error(errorText(error))
    return false
  }
}

export interface Reading<T> {
  value: T | null
  error: string | null
  setValue: (value: T) => void
  reload: () => void
}

/** Reads a value from the hardware, again each time `deps` change. */
export function useReading<T>(
  read: () => Promise<T>,
  enabled: boolean,
  deps: unknown[]
): Reading<T> {
  const [value, setValue] = useState<T | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [tick, setTick] = useState(0)
  const readRef = useRef(read)
  readRef.current = read

  useEffect(() => {
    if (!enabled) return
    let stale = false
    readRef
      .current()
      .then((next) => {
        if (stale) return
        setValue(next)
        setError(null)
      })
      .catch((e: unknown) => {
        if (!stale) setError(errorText(e))
      })
    return () => {
      stale = true
    }
  }, [enabled, tick, ...deps])

  const reload = useCallback(() => setTick((n) => n + 1), [])
  return { value, error, setValue, reload }
}

/**
 * The keys held down, by physical position, while this window has the focus.
 * Molette never listens to what is typed elsewhere.
 */
export function usePressedKeys(): ReadonlySet<string> {
  const [pressed, setPressed] = useState<ReadonlySet<string>>(new Set())

  useEffect(() => {
    const press = ({ code, repeat }: KeyboardEvent) => {
      if (!repeat) setPressed((keys) => new Set(keys).add(code))
    }
    const release = ({ code }: KeyboardEvent) =>
      setPressed((keys) => {
        const next = new Set(keys)
        next.delete(code)
        return next
      })
    // A key released in another window is never reported here.
    const clear = () => setPressed(new Set())
    // Captured, because open menus keep keys to themselves.
    window.addEventListener("keydown", press, true)
    window.addEventListener("keyup", release, true)
    window.addEventListener("blur", clear)
    return () => {
      window.removeEventListener("keydown", press, true)
      window.removeEventListener("keyup", release, true)
      window.removeEventListener("blur", clear)
    }
  }, [])

  return pressed
}
