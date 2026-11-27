import { useState } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { format } from "date-fns";
import { LogOut } from "lucide-react";
import { toast } from "sonner";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import {
  AlertDialog, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
  AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, moneyInputOptions } from "@/shared/components/ui/money-input";
import { Badge } from "@/shared/components/ui/badge";
import { formatMoney } from "@/shared/lib/utils";
import { useCloseShift } from "../hooks/useShifts";
import { closeShiftSchema, type CloseShiftInput, type Shift } from "../schemas/shiftSchema";

export function ShiftBar({ shift }: { shift: Shift }) {
  const [open, setOpen] = useState(false);
  const auth = useAuthStatus();
  const { canViewBilling } = usePermissions();
  const canClose =
    auth.data?.currentUser?.role === "admin" ||
    auth.data?.currentUser?.role === "reception";

  return (
    <div className="mb-6 flex flex-wrap items-center gap-x-6 gap-y-2 rounded-lg border bg-card px-4 py-3 text-sm">
      <div className="flex items-center gap-2">
        <Badge variant="default" className="capitalize">{shift.shiftType}</Badge>
        <span className="font-medium">{shift.businessDate}</span>
      </div>
      <span className="text-muted-foreground">
        Opened {format(new Date(shift.openedAt), "h:mm a")}
      </span>
      {canViewBilling && (
        <span className="text-muted-foreground">
          Opening cash <span className="font-medium text-foreground">{formatMoney(shift.openingCashPaise)}</span>
        </span>
      )}
      {canClose && (
        <AlertDialog open={open} onOpenChange={setOpen}>
          <AlertDialogTrigger asChild>
            <Button variant="outline" size="sm" className="ml-auto">
              <LogOut /> Close shift
            </Button>
          </AlertDialogTrigger>
          {open && <CloseShiftForm key={shift.id} shift={shift} onDone={() => setOpen(false)} />}
        </AlertDialog>
      )}
    </div>
  );
}

function CloseShiftForm({ shift, onDone }: { shift: Shift; onDone: () => void }) {
  const closeShift = useCloseShift();
  const form = useForm<CloseShiftInput>({
    resolver: zodResolver(closeShiftSchema),
    defaultValues: {
      shiftId: shift.id,
      actualCashPaise: shift.openingCashPaise,
      notes: null,
    },
  });
  const { register, formState } = form;

  const onSubmit = form.handleSubmit((values) =>
    closeShift.mutate(values, {
      onSuccess: () => {
        toast.success("Shift closed");
        onDone();
      },
      onError: (error) => toast.error(error.message),
    })
  );

  return (
    <AlertDialogContent>
      <form onSubmit={onSubmit}>
        <AlertDialogHeader>
          <AlertDialogTitle>Close this shift?</AlertDialogTitle>
          <AlertDialogDescription>
            Closing is irreversible. Any visit still open will prevent the shift from closing.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <div className="space-y-4 py-4">
          <div className="space-y-2">
            <Label htmlFor="actual-cash">Actual cash counted (PKR)</Label>
            <MoneyInput
              id="actual-cash"
              {...register("actualCashPaise", moneyInputOptions())}
            />
            {formState.errors.actualCashPaise && (
              <p role="alert" className="text-xs text-destructive">
                {formState.errors.actualCashPaise.message}
              </p>
            )}
          </div>
          <div className="space-y-2">
            <Label htmlFor="close-notes">Notes (optional)</Label>
            <Input id="close-notes" placeholder="Cash short by Rs 20" {...register("notes")} />
          </div>
        </div>
        <AlertDialogFooter>
          <AlertDialogCancel type="button">Cancel</AlertDialogCancel>
          <Button type="submit" disabled={closeShift.isPending}>
            {closeShift.isPending ? "Closing…" : "Close shift"}
          </Button>
        </AlertDialogFooter>
      </form>
    </AlertDialogContent>
  );
}
