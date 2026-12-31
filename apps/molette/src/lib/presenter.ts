import { appName } from "./labels"
import type { AppRef } from "./types"

const POWERPOINT = { id: "exe:powerpnt.exe", name: "PowerPoint" }

/** A key that outlives an update which moves the application's folder. */
function programKey(id: string): string {
  const file = id.split(/[\\/]/).pop() ?? id
  return /\.exe$/i.test(file) ? `exe:${file.toLowerCase()}` : id
}

/** What to call a chosen application, opened recently or not. */
export function programName(key: string, recent: AppRef[]): string {
  if (key === POWERPOINT.id) return POWERPOINT.name
  const known = recent.find((app) => programKey(app.id) === key)
  return appName(known?.id ?? key, recent)
}

/** What can still be added: PowerPoint, then what was used recently. */
export function appChoices(chosen: string[], recent: AppRef[]): AppRef[] {
  const choices = new Map([[POWERPOINT.id, POWERPOINT]])
  for (const app of recent) {
    const id = programKey(app.id)
    if (!choices.has(id)) choices.set(id, { id, name: programName(id, recent) })
  }
  return [...choices.values()].filter((app) => !chosen.includes(app.id))
}
