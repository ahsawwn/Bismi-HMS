import * as React from "react"
import { ResponsiveContainer, Tooltip } from "recharts"

import { cn } from "@/shared/lib/utils"

export interface ChartEntry {
  name?: string | number
  value?: string | number
  color?: string
  dataKey?: string | number
}

export interface ChartTooltipContentProps {
  active?: boolean
  payload?: ChartEntry[]
  label?: string | number
  config?: Record<string, { label?: string }>
  formatValue?: (value: number) => string
}

interface ChartContainerProps extends React.ComponentProps<"div"> {
  config: Record<string, { label?: string; color?: string }>
  children: React.ReactElement
}

export function ChartContainer({ config, className, children, ...props }: ChartContainerProps) {
  return (
    <div className={cn("w-full", className)} {...props}>
      <ResponsiveContainer width="100%" height="100%">
        {children}
      </ResponsiveContainer>
    </div>
  )
}

export function ChartTooltip(props: React.ComponentProps<typeof Tooltip>) {
  return <Tooltip cursor={{ fill: "var(--muted)" }} isAnimationActive={false} {...props} />
}

export function ChartTooltipContent({
  active,
  payload,
  label,
  config,
  formatValue,
}: ChartTooltipContentProps) {
  if (!active || !payload?.length) return null
  return (
    <div className="rounded-md border bg-background px-3 py-2 text-xs shadow-md">
      {label !== undefined && <p className="mb-1 font-medium">{label}</p>}
      {payload.map((entry, index) => (
        <div key={`${String(entry.dataKey)}-${index}`} className="flex items-center gap-2">
          <span className="size-2 rounded-full" style={{ background: entry.color }} />
          <span className="text-muted-foreground">
            {config?.[String(entry.dataKey)]?.label ?? entry.name}
          </span>
          <span className="ml-auto font-medium tabular-nums">
            {formatValue ? formatValue(Number(entry.value ?? 0)) : String(entry.value ?? "")}
          </span>
        </div>
      ))}
    </div>
  )
}
