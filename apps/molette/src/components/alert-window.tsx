import { listen } from "@tauri-apps/api/event"
import { X } from "lucide-react"
import { useEffect, useState } from "react"
import { BatteryIcon } from "@/components/battery"
import { Button } from "@/components/ui/button"
import { api } from "@/lib/api"
import { alertText } from "@/lib/battery"
import type { BatteryAlert } from "@/lib/types"

/** The whole content of the window that `alerts.rs` opens above the others. */
export function AlertWindow() {
  const [alerts, setAlerts] = useState<BatteryAlert[]>([])

  useEffect(() => {
    const refresh = () => void api.batteryAlerts().then(setAlerts)
    const unlisten = listen("alerts-changed", refresh)
    // Read after subscribing, so no alert falls in between.
    void unlisten.then(refresh)
    return () => void unlisten.then((stop) => stop())
  }, [])

  return (
    <div
      role="alert"
      className="relative h-full divide-y divide-border/60 overflow-hidden"
    >
      {alerts.map((alert) => {
        const { name, percentage, full } = alert
        const fill = percentage ?? (full ? 100 : 10)
        return (
          <div key={name} className="flex h-18 items-center gap-4 pr-14 pl-5">
            <BatteryIcon charge={{ percentage, fill, charging: full }} />
            <div className="min-w-0">
              <p className="truncate text-sm font-medium">{name}</p>
              <p className="text-sm text-muted-foreground">
                {alertText(alert)}
              </p>
            </div>
          </div>
        )
      })}
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label="Fermer"
        className="absolute top-5 right-4 text-muted-foreground"
        onClick={() => void api.dismissBatteryAlerts()}
      >
        <X />
      </Button>
    </div>
  )
}
