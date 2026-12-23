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
}

/** One headline figure: tinted icon, label, value, hint. */
export function StatCard({ icon: Icon, label, value, hint, loading, valueClassName, to }: StatCardProps) {
  const className = "flex min-w-0 items-start gap-3 rounded-xl border bg-card p-5 text-left shadow-card";
  const body = (
    <>
      <span className="flex size-10 shrink-0 items-center justify-center rounded-md bg-primary/10 text-primary">
        <Icon className="size-5" aria-hidden="true" />
      </span>
      <span className="min-w-0 flex-1 space-y-0.5">
        <span className="block truncate text-[13px] text-muted-foreground">{label}</span>
        {loading ? (
          <Skeleton className="h-7 w-24" />
        ) : (
          <span className={cn("tabular block truncate text-[22px] leading-7 font-semibold tracking-tight", valueClassName)}>
            {value}
          </span>
        )}
        {hint && <span className="block truncate text-xs text-muted-foreground">{hint}</span>}
      </span>
    </>
  );
  if (!to) return <div className={className}>{body}</div>;
  return (
    <Link
      to={to}
      className={cn(
        className,
        "transition-[box-shadow,transform] outline-none hover:shadow-elevated active:scale-[0.99] focus-visible:ring-2 focus-visible:ring-ring motion-reduce:transform-none",
      )}
    >
      {body}
    </Link>
  );
}
