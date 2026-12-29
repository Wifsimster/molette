import { ButtonsTab } from "@/components/buttons-tab"
import { DeviceTab } from "@/components/device-tab"
import { PageHeader } from "@/components/page-header"
import { PointerTab } from "@/components/pointer-tab"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { WheelTab } from "@/components/wheel-tab"
import type { AppRef, Battery, CatalogEntry, Device } from "@/lib/types"

function batteryText({ percentage, level, status }: Battery): string | null {
  const charging = status.startsWith("Charging")
  if (percentage !== null)
    return `${percentage} %${charging ? ", en charge" : ""}`
  if (charging) return "En charge"
  return level === "Low" || level === "Critical" ? "Batterie faible" : null
}

export function DevicePage({
  device,
  catalog,
  apps,
}: {
  device: Device
  catalog: CatalogEntry[]
  apps: AppRef[]
}) {
  const { buttons, capabilities, online, connection, battery } = device
  const detail = online
    ? [connection, battery && batteryText(battery)].filter(Boolean).join(" · ")
    : "Hors ligne"
  const first =
    buttons.length > 0 ? "buttons" : capabilities.pointer ? "pointer" : "device"

  return (
    <>
      <PageHeader title={device.name} detail={detail} />
      <Tabs defaultValue={first} className="gap-6 pt-6">
        <TabsList variant="line" className="-ml-1.5 gap-3">
          {buttons.length > 0 && (
            <TabsTrigger value="buttons">Boutons</TabsTrigger>
          )}
          {capabilities.pointer && (
            <TabsTrigger value="pointer">Pointeur</TabsTrigger>
          )}
          {capabilities.hires_wheel && (
            <TabsTrigger value="wheel">Molette</TabsTrigger>
          )}
          <TabsTrigger value="device">Appareil</TabsTrigger>
        </TabsList>
        <TabsContent value="buttons">
          <ButtonsTab device={device} catalog={catalog} apps={apps} />
        </TabsContent>
        <TabsContent value="pointer" className="max-w-2xl">
          <PointerTab device={device} />
        </TabsContent>
        <TabsContent value="wheel" className="max-w-2xl">
          <WheelTab device={device} />
        </TabsContent>
        <TabsContent value="device" className="max-w-2xl">
          <DeviceTab device={device} />
        </TabsContent>
      </Tabs>
    </>
  )
}
