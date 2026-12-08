import { useState } from "react";
import { MoreHorizontal } from "lucide-react";
import { toast } from "sonner";

import { CloseShiftDialog } from "@/features/shifts/components/CloseShiftDialog";
import { PauseShiftDialog } from "@/features/shifts/components/PauseShiftDialog";
import { useResumeShift } from "@/features/shifts/hooks/useShifts";
import type { ShiftContext, ShiftWorkRow } from "@/features/shifts/schemas/shiftSchema";
import { AlertDialog } from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import {
  DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";

/** The close dialog works from the shell's money-free shift context. */
function contextOf(shift: ShiftWorkRow): ShiftContext {
  return {
    id: shift.shiftId,
    shiftType: shift.shiftType,
    businessDate: shift.businessDate,
    openedAt: shift.openedAt,
    status: shift.status === "paused" ? "paused" : "open",
    state: shift.status === "paused" ? "paused" : "active",
    own: false,
    pausedAt: null,
    pauseReason: null,
    pausedBy: null,
    lateMinutes: shift.lateMinutes,
    workedMinutes: shift.workedMinutes,
    pauseCount: shift.pauseCount,
  };
}

/**
 * Admin override on someone's running shift: force pause, resume or close.
 * No OTP; the server audits each one under the admin's name.
 */
export function AdminShiftActions({ shift }: { shift: ShiftWorkRow }) {
  const [pausing, setPausing] = useState(false);
  const [closing, setClosing] = useState(false);
  const resume = useResumeShift();
  const name = shift.fullName ?? shift.username ?? "this user";

  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" size="icon" className="size-7" aria-label={`Shift actions for ${name}`}>
            <MoreHorizontal />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          {shift.status === "open" ? (
            <DropdownMenuItem onSelect={() => setPausing(true)}>Force pause</DropdownMenuItem>
          ) : (
            <DropdownMenuItem
              onSelect={() =>
                resume.mutate(shift.shiftId, {
                  onSuccess: () => toast.success(`${name}'s shift resumed`),
                  onError: (error) => toast.error(error.message),
                })
              }
            >
              Force resume
            </DropdownMenuItem>
          )}
          <DropdownMenuItem onSelect={() => setClosing(true)}>Force close…</DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      {pausing && (
        <PauseShiftDialog shiftId={shift.shiftId} open={pausing} onOpenChange={setPausing} ownerName={name} />
      )}
      <AlertDialog open={closing} onOpenChange={setClosing}>
        {closing && <CloseShiftDialog shift={contextOf(shift)} onDone={() => setClosing(false)} />}
      </AlertDialog>
    </>
  );
}
