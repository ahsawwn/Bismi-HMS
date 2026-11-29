import { useState } from "react";
import { Clock4, LogIn } from "lucide-react";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Button } from "@/shared/components/ui/button";
import { cn } from "@/shared/lib/utils";
import { useCheckIn, useMyAttendance } from "../hooks/useAttendance";
import { formatClock } from "../lib/time";
import { dutyStatus } from "../schemas/attendanceSchema";
import { CheckOutDialog } from "./CheckOutDialog";

/**
 * Top-bar duty control for staff (not admin): "Check in" until checked in,
 * then "On duty since 09:14", which opens check-out (needs a reception code).
 */
export function DutyStatusButton({ className }: { className?: string }) {
  const { user } = useAuth();
  const isStaff = user !== null && user.role !== "admin";
  const mine = useMyAttendance(isStaff);
  const checkIn = useCheckIn();
  const [checkingOut, setCheckingOut] = useState(false);

  if (!isStaff || mine.isPending || mine.isError) return null;
  const attendance = mine.data;

  if (attendance && dutyStatus(attendance) === "on-duty") {
    return (
      <>
        <Button
          size="sm"
          variant="outline"
          className={cn("h-9 gap-1.5", className)}
          onClick={() => setCheckingOut(true)}
          aria-label={`On duty since ${formatClock(attendance.checkInAt)}. Check out`}
        >
          <Clock4 className="text-primary" aria-hidden="true" />
          <span className="truncate">
            On duty since <span className="tabular">{formatClock(attendance.checkInAt)}</span>
          </span>
        </Button>
        <CheckOutDialog
          open={checkingOut}
          onOpenChange={setCheckingOut}
          since={attendance.checkInAt}
        />
      </>
    );
  }

  return (
    <Button
      size="sm"
      className={cn("h-9", className)}
      loading={checkIn.isPending}
      onClick={() =>
        checkIn.mutate(undefined, {
          onSuccess: (record) => toast.success(`Checked in at ${formatClock(record.checkInAt)}`),
          onError: (error) => toast.error(error.message),
        })
      }
    >
      <LogIn aria-hidden="true" /> Check in
    </Button>
  );
}
