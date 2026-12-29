import { Button } from "@/components/ui/button"
import { Skeleton } from "@/components/ui/skeleton"
import type { Reading } from "@/hooks"
import type { Device } from "@/lib/types"

/** Stands in for hardware settings that are loading, asleep or failing. */
export function Unreadable({
  device,
  reading,
}: {
  device: Pick<Device, "name" | "online">
  reading: Pick<Reading<unknown>, "error" | "reload">
}) {
  if (!device.online) {
    return (
      <p className="text-sm text-muted-foreground">
        {device.name} est hors ligne. Allumez ou bougez l’appareil pour lire ses
        réglages.
      </p>
    )
  }
  if (reading.error) {
    return (
      <div className="space-y-3">
        <p className="text-sm text-muted-foreground">{reading.error}.</p>
        <Button variant="outline" size="sm" onClick={reading.reload}>
          Réessayer
        </Button>
      </div>
    )
  }
  return (
    <div className="space-y-3" aria-busy>
      <Skeleton className="h-14 w-full" />
      <Skeleton className="h-14 w-full" />
    </div>
  )
}
