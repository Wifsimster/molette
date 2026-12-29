import type { ReactNode } from "react"

export function PageHeader({
  title,
  detail,
}: {
  title: string
  detail?: ReactNode
}) {
  return (
    <header className="min-w-0">
      <h1 className="truncate text-2xl font-semibold tracking-tight">
        {title}
      </h1>
      {detail && (
        <p className="mt-1.5 flex items-center gap-3 text-sm text-muted-foreground">
          {detail}
        </p>
      )}
    </header>
  )
}
