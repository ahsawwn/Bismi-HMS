import { PauseCircle } from "lucide-react";

import { formatClock } from "@/features/attendance/lib/time";
import type { ShiftContext } from "../schemas/shiftSchema";
import { ResumeShiftButton } from "./ResumeShiftButton";

/** App-wide while the caller's own shift is paused. Reads keep working. */
export function PausedShiftBanner({ shift }: { shift: ShiftContext }) {
  const byAdmin = shift.pausedBy ? ` by ${shift.pausedBy}` : "";
  return (
    <div
      role="status"
      className="mb-4 flex flex-wrap items-center gap-3 rounded-lg border border-amber-500/40 bg-amber-500/10 px-4 py-3 text-sm"
    >
      <PauseCircle className="size-5 shrink-0 text-amber-600 dark:text-amber-400" aria-hidden="true" />
      <p className="min-w-0 flex-1">
        <span className="font-medium">Shift paused{byAdmin}</span>
        <span className="text-muted-foreground">
          {" "}
          since <span className="tabular">{formatClock(shift.pausedAt)}</span> — resume to take
          payments, register visits or move stock.
        </span>
      </p>
      <ResumeShiftButton shiftId={shift.id} pausedAt={shift.pausedAt} />
    </div>
  );
}
