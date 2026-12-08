import { useState } from "react";
import { Clock4, LogIn, PauseCircle } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { cn } from "@/shared/lib/utils";
import { useMyAttendanceState } from "../../hooks/useQrAttendance";
import { formatClock } from "../../lib/time";
import { StationCodeDialog } from "./StationCodeDialog";

/**
 * Top-bar duty control while QR attendance is on: every action needs the
 * attendance station's code (or a phone scan of its QR).
 */
export function QrDutyButton({ className }: { className?: string }) {
  const state = useMyAttendanceState();
  const [open, setOpen] = useState(false);
  if (state.isPending || state.isError) return null;
  const mine = state.data;

  const label = !mine.checkedIn ? (
    <>
      <LogIn aria-hidden="true" /> Check in
    </>
  ) : mine.paused ? (
    <>
      <PauseCircle className="text-muted-foreground" aria-hidden="true" /> Paused · Resume
    </>
  ) : (
    <>
      <Clock4 className="text-primary" aria-hidden="true" />
      <span className="truncate">
        On duty since <span className="tabular">{formatClock(mine.checkInAt)}</span>
      </span>
    </>
  );

  return (
    <>
      <Button
        size="sm"
        variant={mine.checkedIn ? "outline" : "default"}
        className={cn("h-9 gap-1.5", className)}
        onClick={() => setOpen(true)}
      >
        {label}
      </Button>
      <StationCodeDialog open={open} onOpenChange={setOpen} state={mine} />
    </>
  );
}
