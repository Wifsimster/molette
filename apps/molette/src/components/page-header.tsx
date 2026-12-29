export function PageHeader({
  title,
  detail,
}: {
  title: string
  detail?: string
}) {
  return (
    <header className="min-w-0">
      <h1 className="truncate text-2xl font-semibold tracking-tight">
        {title}
      </h1>
      {detail && <p className="mt-1 text-sm text-muted-foreground">{detail}</p>}
    </header>
  )
}
