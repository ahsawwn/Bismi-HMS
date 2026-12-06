import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useCheckOut } from "../hooks/useAttendance";
import { formatClock, formatWorked } from "../lib/time";
import { checkOutFormSchema, type CheckOutFormInput } from "../schemas/attendanceSchema";
import { OtpField } from "./OtpField";

interface CheckOutDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  since: string;
}

export function CheckOutDialog({ open, onOpenChange, since }: CheckOutDialogProps) {
  const checkOut = useCheckOut();
  const form = useForm<CheckOutFormInput>({
    resolver: zodResolver(checkOutFormSchema),
    defaultValues: { otpCode: "" },
  });
  const close = () => {
    form.reset();
    onOpenChange(false);
  };
  const guard = useGuardedClose(form.formState.isDirty, close);

  const onSubmit = form.handleSubmit((values) =>
    checkOut.mutate(values.otpCode, {
      onSuccess: (attendance) => {
        toast.success(`Checked out — ${formatWorked(attendance.workedMinutes)} on duty`);
        close();
      },
      onError: (error) => toast.error(error.message),
    }),
  );

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? onOpenChange(true) : guard.requestClose())}>
        <DialogContent size="sm" {...guard.contentProps}>
          <form onSubmit={onSubmit}>
            <DialogHeader>
              <DialogTitle>Check out</DialogTitle>
              <DialogDescription>
                On duty since <span className="tabular">{formatClock(since)}</span>.
              </DialogDescription>
            </DialogHeader>
            <DialogBody>
              <FormErrorBanner mutation={checkOut} />
              <OtpField
                id="check-out-otp"
                registration={form.register("otpCode")}
                error={form.formState.errors.otpCode?.message}
              />
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" className="pointer-coarse:h-11" onClick={guard.requestClose}>
                Cancel
              </Button>
              <Button type="submit" className="pointer-coarse:h-11" loading={checkOut.isPending}>
                {checkOut.isPending ? "Checking out…" : "Check out"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
