import { useState } from "react";
import { Clock4, LogIn, LogOut } from "lucide-react";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Button } from "@/shared/components/ui/button";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { cn } from "@/shared/lib/utils";
import { useCheckIn, useCheckOut, useMyAttendance } from "../hooks/useAttendance";
import { formatClock, formatWorked } from "../lib/time";
import { dutyStatus } from "../schemas/attendanceSchema";
import { CheckOutDialog } from "./CheckOutDialog";
import { QrDutyButton } from "./qr/QrDutyButton";
import { useQrSettings } from "../hooks/useQrAttendance";

/**
 * Top-bar duty control for staff (not admin). Reception works a fixed desk:
 * it always gets a plain button, no QR and no OTP, whatever the global QR
 * setting is. Every other staff role keeps QR when it is on, else the OTP
 * check-out.
 */
export function DutyStatusButton({ className }: { className?: string }) {
  const { user } = useAuth();
  const isStaff = user !== null && user.role !== "admin";
  const settings = useQrSettings();
  if (!isStaff || settings.isPending) return null;
  if (user.role === "reception") return <ManualDutyButton className={className} />;
  if (settings.data?.enabled) return <QrDutyButton className={className} />;
  return <OtpDutyButton className={className} />;
}

/** Reception's button-only check-in/out — no camera, no code entry. */
function ManualDutyButton({ className }: { className?: string }) {
  const mine = useMyAttendance(true);
  const checkIn = useCheckIn();
  const checkOut = useCheckOut();
  const [confirming, setConfirming] = useState(false);

  if (mine.isPending || mine.isError) return null;
  const attendance = mine.data;

  if (attendance && dutyStatus(attendance) === "on-duty") {
    return (
      <>
        <Button
          size="sm"
          variant="outline"
          className={cn("h-9 gap-1.5", className)}
          onClick={() => setConfirming(true)}
          aria-label={`On duty since ${formatClock(attendance.checkInAt)}. End shift`}
        >
          <Clock4 className="text-primary" aria-hidden="true" />
          <span className="truncate">
            On duty since <span className="tabular">{formatClock(attendance.checkInAt)}</span>
          </span>
        </Button>
        <AlertDialog open={confirming} onOpenChange={setConfirming}>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>End shift?</AlertDialogTitle>
              <AlertDialogDescription>
                Checked in since <span className="tabular">{formatClock(attendance.checkInAt)}</span>. No code is
                needed — this just checks you out.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Cancel</AlertDialogCancel>
              <AlertDialogAction
                onClick={() =>
                  checkOut.mutate("", {
                    onSuccess: (record) => {
                      toast.success(`Checked out — ${formatWorked(record.workedMinutes)} on duty`);
                      setConfirming(false);
                    },
                    onError: (error) => toast.error(error.message),
                  })
                }
              >
                <LogOut /> End shift
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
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
      <LogIn aria-hidden="true" /> Start my shift
    </Button>
  );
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
