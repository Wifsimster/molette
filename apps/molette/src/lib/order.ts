const KEY = "sidebar-order"

/** The saved order, as a list of device slots. */
export function loadOrder(): string[] {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(KEY) ?? "[]")
    return Array.isArray(saved)
      ? saved.filter((slot): slot is string => typeof slot === "string")
      : []
  } catch {
    return []
  }
}

export function saveOrder(order: string[]) {
  localStorage.setItem(KEY, JSON.stringify(order))
}

/** Sorts by saved order; a device never moved comes after those that were. */
export function inOrder<T extends { slot: string }>(
  items: T[],
  order: string[]
): T[] {
  const rank = ({ slot }: T) => {
    const index = order.indexOf(slot)
    return index < 0 ? order.length : index
  }
  return items.toSorted((a, b) => rank(a) - rank(b))
}

/** Records the order on screen; a device not connected now keeps its place. */
export function reorder(order: string[], shown: string[]): string[] {
  const rest = [...shown]
  const merged = order.map((slot) =>
    shown.includes(slot) ? (rest.shift() ?? slot) : slot
  )
  return [...merged, ...rest]
}
