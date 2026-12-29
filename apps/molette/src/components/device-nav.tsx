import {
  closestCenter,
  DndContext,
  PointerSensor,
  useSensor,
  useSensors,
  type DragEndEvent,
} from "@dnd-kit/core"
import {
  arrayMove,
  SortableContext,
  useSortable,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable"
import { CSS } from "@dnd-kit/utilities"
import type { LucideIcon } from "lucide-react"
import type { ComponentProps, KeyboardEvent, ReactNode } from "react"
import { BatteryIcon } from "@/components/battery"
import type { Charge } from "@/lib/battery"
import { cn } from "@/lib/utils"

export interface NavDevice {
  id: string
  /** What its place is remembered by: `id` can change with the USB port. */
  slot: string
  name: string
  icon: LucideIcon
  charge: Charge | null
}

/** The devices, reordered by dragging or with Alt and the arrow keys. */
export function DeviceNav({
  devices,
  page,
  onOpen,
  onReorder,
  onDragging,
}: {
  devices: NavDevice[]
  page: string | null | undefined
  onOpen: (id: string) => void
  onReorder: (devices: NavDevice[]) => void
  onDragging: (dragging: boolean) => void
}) {
  // A few pixels of travel tell a drag from a click.
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 6 } })
  )
  const move = (from: number, to: number) => {
    if (from !== to && from >= 0 && to >= 0 && to < devices.length)
      onReorder(arrayMove(devices, from, to))
  }
  const indexOf = (id: unknown) => devices.findIndex((d) => d.id === id)
  const drop = ({ active, over }: DragEndEvent) => {
    onDragging(false)
    if (over) move(indexOf(active.id), indexOf(over.id))
  }

  return (
    <DndContext
      sensors={sensors}
      collisionDetection={closestCenter}
      modifiers={[({ transform }) => ({ ...transform, x: 0 })]}
      autoScroll={false}
      onDragStart={() => onDragging(true)}
      onDragCancel={() => onDragging(false)}
      onDragEnd={drop}
    >
      <SortableContext items={devices} strategy={verticalListSortingStrategy}>
        {devices.map((device, index) => (
          <SortableItem
            key={device.id}
            device={device}
            current={device.id === page}
            onClick={() => onOpen(device.id)}
            onKeyDown={(event) => {
              if (!event.altKey) return
              const step = { ArrowUp: -1, ArrowDown: 1 }[event.key]
              if (!step) return
              event.preventDefault()
              move(index, index + step)
            }}
          />
        ))}
      </SortableContext>
    </DndContext>
  )
}

function SortableItem({
  device,
  current,
  onClick,
  onKeyDown,
}: {
  device: NavDevice
  current: boolean
  onClick: () => void
  onKeyDown: (event: KeyboardEvent) => void
}) {
  const { setNodeRef, listeners, transform, transition, isDragging, active } =
    useSortable({ id: device.id })
  return (
    <NavItem
      ref={setNodeRef}
      icon={device.icon}
      current={current}
      trailing={device.charge && <BatteryIcon charge={device.charge} />}
      aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
      style={{ transform: CSS.Translate.toString(transform), transition }}
      className={cn(
        // The gliding marker is off during a drag.
        active && current && "bg-accent",
        isDragging &&
          "z-10 cursor-grabbing bg-accent text-foreground shadow-lg ring-1 ring-border"
      )}
      {...listeners}
      onClick={onClick}
      onKeyDown={onKeyDown}
    >
      {device.name}
    </NavItem>
  )
}

export function NavItem({
  icon: Icon,
  current,
  trailing,
  className,
  children,
  ...props
}: ComponentProps<"button"> & {
  icon: LucideIcon
  current: boolean
  trailing?: ReactNode
}) {
  return (
    <button
      type="button"
      aria-current={current ? "page" : undefined}
      className={cn(
        "group flex h-9 items-center gap-2.5 rounded-lg px-2.5 text-left text-sm text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring",
        current && "text-foreground",
        className
      )}
      {...props}
    >
      <Icon className="size-4 shrink-0 transition-transform group-active:scale-90" />
      <span className="min-w-0 flex-1 truncate">{children}</span>
      {trailing}
    </button>
  )
}
