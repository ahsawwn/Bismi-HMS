import type { ReactNode } from "react";
import type { LucideIcon } from "lucide-react";
import { Link } from "react-router-dom";

import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";

interface StatCardProps {
  icon: LucideIcon;
  label: string;
  value: ReactNode;
  hint?: ReactNode;
  loading?: boolean;
  /** Extra classes for the figure, e.g. a warning colour. */
  valueClassName?: string;
  /** Makes the whole card a link. */
  to?: string;
  /** Makes the whole card a button. */
  onClick?: () => void;
  /** A control under the figure; not for clickable cards. */
  action?: ReactNode;
}

/** One headline figure: tinted icon, label, value, hint. */
export function StatCard({ icon: Icon, label, value, hint, loading, valueClassName, to, onClick, action }: StatCardProps) {
  const className = "flex min-w-0 items-start gap-3 rounded-xl border bg-card p-5 text-left shadow-card max-sm:flex-col max-sm:gap-2.5 max-sm:p-4 short:p-3.5";
  const body = (
    <>
      <span className="flex size-10 shrink-0 max-sm:size-8 items-center justify-center rounded-md bg-primary/10 text-primary">
        <Icon className="size-5 max-sm:size-4" aria-hidden="true" />
      </span>
      <span className="w-full min-w-0 flex-1 space-y-0.5">
        <span className="block truncate text-[13px] text-muted-foreground max-sm:whitespace-normal">{label}</span>
        {loading ? (
          <Skeleton className="h-7 w-24" />
        ) : (
          <span className={cn("tabular block truncate text-[22px] leading-7 font-semibold tracking-tight max-sm:text-lg", valueClassName)}>
            {value}
          </span>
        )}
        {hint && !loading && <span className="block text-xs text-muted-foreground">{hint}</span>}
        {action && !loading && <span className="block pt-2">{action}</span>}
      </span>
    </>
  );
  const pressable = cn(
    className,
    "transition-[box-shadow,transform] outline-none hover:shadow-elevated active:scale-[0.99] focus-visible:ring-2 focus-visible:ring-ring motion-reduce:transform-none",
  );
  if (to) return <Link to={to} className={pressable}>{body}</Link>;
  if (onClick) return <button type="button" onClick={onClick} className={pressable}>{body}</button>;
  return <div className={className}>{body}</div>;
}
