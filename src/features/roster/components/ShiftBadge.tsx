import { Badge } from "@/shared/components/ui/badge";
import { cn } from "@/shared/lib/utils";
import { SHIFT_LABEL } from "../lib/week";
import type { ShiftType } from "../schemas/rosterSchema";

// Same tone scheme as StatusBadge: tinted backgrounds with dark-mode pairs.
const styles: Record<ShiftType, string> = {
  morning: "bg-amber-100 text-amber-800 dark:bg-amber-950 dark:text-amber-200",
  evening: "bg-sky-100 text-sky-800 dark:bg-sky-950 dark:text-sky-200",
  night: "bg-indigo-100 text-indigo-800 dark:bg-indigo-950 dark:text-indigo-200",
  off: "bg-muted text-muted-foreground",
};

export function ShiftBadge({ shift, className }: { shift: ShiftType; className?: string }) {
  return (
    <Badge variant="outline" className={cn(styles[shift], className)}>
      {SHIFT_LABEL[shift]}
    </Badge>
  );
}

/** "08:00–14:00", or nothing for an off day. */
export function shiftTimes(start: string | null, end: string | null): string | null {
  if (!start) return null;
  return end ? `${start}–${end}` : start;
}
