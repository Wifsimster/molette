import { BatteryLabel } from "@/components/battery"
import { ButtonsTab } from "@/components/buttons-tab"
import { DeviceTab } from "@/components/device-tab"
import { PageHeader } from "@/components/page-header"
import { PointerTab } from "@/components/pointer-tab"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { WheelTab } from "@/components/wheel-tab"
import { chargeOf } from "@/lib/battery"
import type { AppRef, CatalogEntry, Device } from "@/lib/types"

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
  const charge = battery && chargeOf(battery)
  const detail = online ? (
    <>
      {connection}
      {charge && <BatteryLabel charge={charge} />}
    </>
  ) : (
    "Hors ligne"
  )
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
