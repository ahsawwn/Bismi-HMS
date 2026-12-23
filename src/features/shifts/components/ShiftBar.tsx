import { useState } from "react";
import { format } from "date-fns";
import { LogOut, Pause } from "lucide-react";

import { DutyStatusButton } from "@/features/attendance/components/DutyStatusButton";
import { formatClock, formatWorked } from "@/features/attendance/lib/time";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { AlertDialog, AlertDialogTrigger } from "@/shared/components/ui/alert-dialog";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { cn } from "@/shared/lib/utils";
import { useShiftDefinitions } from "../hooks/useShifts";
import type { ShiftContext } from "../schemas/shiftSchema";
import { CloseShiftDialog } from "./CloseShiftDialog";
import { DeleteShiftButton } from "./DeleteShiftButton";
import { PauseShiftDialog } from "./PauseShiftDialog";
import { ResumeShiftButton } from "./ResumeShiftButton";

/**
 * Own shift: "Morning shift · worked 01:20 · Pause | Close", amber while paused.
 * Clinical roles see the hospital's open shift for context, without actions.
 */
export function ShiftBar({ shift }: { shift: ShiftContext }) {
  const [closing, setClosing] = useState(false);
  const [pausing, setPausing] = useState(false);
  const { canDelete } = usePermissions();
  const definitions = useShiftDefinitions();
  const label =
    definitions.data?.find((item) => item.code === shift.shiftType)?.label ?? shift.shiftType;
  const paused = shift.status === "paused";

  return (
    <div
      className={cn(
        "mb-6 max-md:mb-5 short:mb-4 flex flex-wrap items-center gap-x-6 gap-y-2 rounded-xl border border-border/60 bg-card px-5 py-2.5 text-sm max-md:px-4 short:px-4 short:py-1.5 shadow-card",
        paused && "border-amber-500/40 bg-amber-500/10",
      )}
    >
      <div className="flex items-center gap-2">
        <Badge variant={paused ? "outline" : "default"}>{label} shift</Badge>
        <span className="font-medium">{shift.businessDate}</span>
      </div>
      {shift.own ? (
        <span className="text-muted-foreground">
          {paused ? (
            <>Shift paused since <span className="tabular">{formatClock(shift.pausedAt)}</span></>
          ) : (
            <>Worked <span className="tabular">{formatWorked(shift.workedMinutes)}</span></>
          )}
          {shift.lateMinutes > 0 && ` · opened ${shift.lateMinutes} min late`}
        </span>
      ) : (
        <span className="text-muted-foreground">
          Opened {format(new Date(`${shift.openedAt.replace(" ", "T")}Z`), "h:mm a")}
        </span>
      )}
      <div className="ml-auto flex flex-wrap items-center justify-end gap-2 max-md:ml-0 max-md:w-full max-md:justify-start">
        <DutyStatusButton className="max-w-44" />
        {shift.own && canDelete && <DeleteShiftButton shiftId={shift.id} />}
        {shift.own &&
          (paused ? (
            <ResumeShiftButton shiftId={shift.id} pausedAt={shift.pausedAt} />
          ) : (
            <Button variant="outline" size="sm" onClick={() => setPausing(true)}>
              <Pause /> Pause
            </Button>
          ))}
        {shift.own && (
          <AlertDialog open={closing} onOpenChange={setClosing}>
            <AlertDialogTrigger asChild>
              <Button variant="outline" size="sm">
                <LogOut /> Close
              </Button>
            </AlertDialogTrigger>
            {closing && (
              <CloseShiftDialog key={shift.id} shift={shift} onDone={() => setClosing(false)} />
            )}
          </AlertDialog>
        )}
      </div>
      {shift.own && pausing && (
        <PauseShiftDialog shiftId={shift.id} open={pausing} onOpenChange={setPausing} />
      )}
    </div>
  );
}
