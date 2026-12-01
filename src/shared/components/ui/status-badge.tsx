import { Badge } from "./badge";
import { cn } from "@/shared/lib/utils";

export type StatusKind =
  | "draft"
  | "finalized"
  | "paid"
  | "partial"
  | "unpaid"
  | "voided"
  | "pending"
  | "overdue"
  | "active"
  | "inactive";

const styles: Record<StatusKind, string> = {
  draft: "bg-amber-100 text-amber-800 dark:bg-amber-950 dark:text-amber-200",
  finalized: "bg-emerald-100 text-emerald-800 dark:bg-emerald-950 dark:text-emerald-200",
  paid: "bg-emerald-100 text-emerald-800 dark:bg-emerald-950 dark:text-emerald-200",
  partial: "bg-amber-100 text-amber-800 dark:bg-amber-950 dark:text-amber-200",
  unpaid: "bg-red-100 text-red-800 dark:bg-red-950 dark:text-red-200",
  voided: "bg-muted text-muted-foreground",
  pending: "bg-amber-100 text-amber-800 dark:bg-amber-950 dark:text-amber-200",
  overdue: "bg-red-100 text-red-800 dark:bg-red-950 dark:text-red-200",
  active: "bg-emerald-100 text-emerald-800 dark:bg-emerald-950 dark:text-emerald-200",
  inactive: "bg-muted text-muted-foreground",
};

export function StatusBadge({
  status,
  label,
  className,
}: {
  status: StatusKind;
  label?: string;
  className?: string;
}) {
  return (
    <Badge variant="outline" className={cn(styles[status], "capitalize", className)}>
      {label ?? status}
    </Badge>
  );
}
