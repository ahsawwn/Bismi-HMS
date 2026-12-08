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
import { QrDutyButton } from "./qr/QrDutyButton";
import { useQrSettings } from "../hooks/useQrAttendance";

/**
 * Top-bar duty control for staff (not admin). With QR attendance on, every
 * action takes the attendance station's code; with it off, check-in is free
 * and check-out needs a reception OTP.
 */
export function DutyStatusButton({ className }: { className?: string }) {
  const { user } = useAuth();
  const isStaff = user !== null && user.role !== "admin";
  const settings = useQrSettings();
  if (!isStaff || settings.isPending) return null;
  if (settings.data?.enabled) return <QrDutyButton className={className} />;
  return <OtpDutyButton className={className} />;
}

function OtpDutyButton({ className }: { className?: string }) {
  const mine = useMyAttendance(true);
  const checkIn = useCheckIn();
  const [checkingOut, setCheckingOut] = useState(false);

  if (mine.isPending || mine.isError) return null;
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
