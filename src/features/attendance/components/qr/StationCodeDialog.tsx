import { useState } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";
import { z } from "zod";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useScanStationCode } from "../../hooks/useQrAttendance";
import { formatClock, formatWorked } from "../../lib/time";
import {
  ACTION_LABELS, stationCodeSchema, type AttendanceAction, type AttendanceState,
} from "../../schemas/qrAttendanceSchema";
import { PendingOverrideNotice } from "./PendingOverrideNotice";
import { RequestOverrideDialog } from "./RequestOverrideDialog";
import { StationCodeField } from "./StationCodeField";

const formSchema = z.object({ code: stationCodeSchema });

/**
 * Desktop attendance with the station's typed code: check in, pause, resume
 * or check out (shift close lives in the shift bar, with the cash count).
 */
export function StationCodeDialog({
  open, onOpenChange, state,
}: { open: boolean; onOpenChange: (open: boolean) => void; state: AttendanceState }) {
  const choices: AttendanceAction[] = state.choices.filter((choice) => choice !== "shift_close");
  const [picked, setPicked] = useState<AttendanceAction | null>(null);
  const action = picked && choices.includes(picked) ? picked : choices[0];
  const [asking, setAsking] = useState(false);
  const scan = useScanStationCode();
  const form = useForm<z.infer<typeof formSchema>>({
    resolver: zodResolver(formSchema),
    defaultValues: { code: "" },
  });
  const close = () => {
    form.reset();
    setPicked(null);
    onOpenChange(false);
  };
  const guard = useGuardedClose(form.formState.isDirty, close);

  const onSubmit = form.handleSubmit(({ code }) => {
    if (!action) return;
    scan.mutate(
      { code, action },
      {
        onSuccess: (result) => {
          toast.success(result.message);
          close();
        },
        onError: (error) => toast.error(error.message),
      },
    );
  });

  const subtitle = state.checkedIn
    ? `${state.paused ? "Paused" : "On duty"} since ${formatClock(state.checkInAt)} · worked ${formatWorked(state.worked.workedMinutes)} today`
    : "You are not checked in.";

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? onOpenChange(true) : guard.requestClose())}>
        <DialogContent size="sm" {...guard.contentProps}>
          <form onSubmit={onSubmit}>
            <DialogHeader>
              <DialogTitle>Attendance</DialogTitle>
              <DialogDescription className="tabular">{subtitle}</DialogDescription>
            </DialogHeader>
            <DialogBody className="flex flex-col gap-4">
              <FormErrorBanner mutation={scan} />
              {state.pendingOverride && <PendingOverrideNotice request={state.pendingOverride} />}
              {choices.length > 1 && (
                <div className="flex flex-wrap gap-2" role="group" aria-label="What to do">
                  {choices.map((choice) => (
                    <Button
                      key={choice}
                      type="button"
                      size="sm"
                      variant={choice === action ? "default" : "outline"}
                      aria-pressed={choice === action}
                      onClick={() => setPicked(choice)}
                    >
                      {ACTION_LABELS[choice]}
                    </Button>
                  ))}
                </div>
              )}
              <StationCodeField
                id="station-code"
                registration={form.register("code")}
                error={form.formState.errors.code?.message}
              />
              {action && !state.pendingOverride && (
                <Button type="button" variant="link" className="self-start px-0" onClick={() => setAsking(true)}>
                  No code available? Ask an admin
                </Button>
              )}
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>
                Cancel
              </Button>
              <Button type="submit" loading={scan.isPending} disabled={!action}>
                {action ? ACTION_LABELS[action] : "Nothing to do"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
      {action && (
        <RequestOverrideDialog open={asking} onOpenChange={setAsking} action={action} onSent={close} />
      )}
    </>
  );
}
