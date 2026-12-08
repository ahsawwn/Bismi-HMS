import { useState } from "react";
import { format } from "date-fns";
import { LifeBuoy, LogOut, Play, ShieldAlert } from "lucide-react";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { AlertDialog } from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { useResumeOrphanedShift } from "../../hooks/useShiftRecovery";
import type { ShiftContext } from "../../schemas/shiftSchema";
import { CloseShiftDialog } from "../CloseShiftDialog";
import { AdminCloseWithoutCashDialog } from "./AdminCloseWithoutCashDialog";

/**
 * Shown instead of the app when the caller's own shift is orphaned: open, not
 * paused, and nobody working in it. Resume starts a new session; Close takes a
 * cash count (with OTP unless admin); admins may also close without counting.
 */
export function ShiftRecoveryScreen({ shift }: { shift: ShiftContext }) {
  const { user } = useAuth();
  const isAdmin = user?.role === "admin";
  const resume = useResumeOrphanedShift();
  const [dialog, setDialog] = useState<"close" | "force" | null>(null);
  const opened = format(new Date(`${shift.openedAt.replace(" ", "T")}Z`), "d MMM, h:mm a");

  return (
    <div className="flex min-h-dvh items-center justify-center bg-muted/40 p-6">
      <div className="w-full max-w-md space-y-6 rounded-lg border bg-card p-8">
        <div className="flex flex-col items-center gap-3 text-center">
          <div className="rounded-full bg-amber-500/10 p-4 text-amber-600 dark:text-amber-400">
            <LifeBuoy className="size-7" aria-hidden="true" />
          </div>
          <div className="space-y-1">
            <h1 className="text-xl font-semibold">Your previous shift wasn't closed properly</h1>
            <p className="text-sm text-muted-foreground">
              Shift for {shift.businessDate}, opened <span className="tabular">{opened}</span>. What
              would you like to do?
            </p>
          </div>
        </div>
        <div className="grid gap-2">
          <Button
            loading={resume.isPending}
            onClick={() =>
              resume.mutate(shift.id, {
                onSuccess: () => toast.success("Shift resumed"),
                onError: (error) => toast.error(error.message),
              })
            }
          >
            <Play /> Resume this shift
          </Button>
          <Button variant="outline" onClick={() => setDialog("close")}>
            <LogOut /> Close with cash count
          </Button>
          {isAdmin && (
            <Button variant="ghost" className="text-destructive" onClick={() => setDialog("force")}>
              <ShieldAlert /> Close without cash (admin)
            </Button>
          )}
        </div>
      </div>
      <AlertDialog open={dialog !== null} onOpenChange={(open) => !open && setDialog(null)}>
        {dialog === "close" && <CloseShiftDialog recover shift={shift} onDone={() => setDialog(null)} />}
        {dialog === "force" && <AdminCloseWithoutCashDialog shiftId={shift.id} onDone={() => setDialog(null)} />}
      </AlertDialog>
    </div>
  );
}
