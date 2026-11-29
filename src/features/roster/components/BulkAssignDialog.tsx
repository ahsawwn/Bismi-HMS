import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { Label } from "@/shared/components/ui/label";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useBulkAssignRoster } from "../hooks/useRoster";
import { dayCount, SHIFT_DEFAULT_TIMES } from "../lib/week";
import { bulkAssignSchema, type BulkAssignInput, type StaffRoster } from "../schemas/rosterSchema";
import { ShiftInputs } from "./ShiftInputs";
import { StaffChecklist } from "./StaffChecklist";

export function BulkAssignDialog({
  staff,
  from,
  to,
  onClose,
}: {
  staff: StaffRoster[];
  from: string;
  to: string;
  onClose: () => void;
}) {
  const bulk = useBulkAssignRoster();
  const [startTime, endTime] = SHIFT_DEFAULT_TIMES.morning ?? [null, null];
  const form = useForm<BulkAssignInput>({
    resolver: zodResolver(bulkAssignSchema),
    defaultValues: { staffIds: [], fromDate: from, toDate: to, shiftType: "morning", startTime, endTime, notes: null },
  });
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const values = form.watch();
  const total = values.staffIds.length * dayCount(values.fromDate, values.toDate);
  const errors = form.formState.errors;

  const onSubmit = form.handleSubmit((input) =>
    bulk.mutate(input, {
      onSuccess: (result) => {
        toast.success(
          `Set ${result.entries} roster ${result.entries === 1 ? "entry" : "entries"} · ` +
            `${result.notifications} ${result.notifications === 1 ? "notification" : "notifications"}`,
        );
        onClose();
      },
      onError: (error) => toast.error(error.message),
    }),
  );

  return (
    <>
      <Dialog open onOpenChange={(open) => !open && guard.requestClose()}>
        <DialogContent {...guard.contentProps} className="sm:max-w-xl">
          <DialogHeader>
            <DialogTitle>Bulk assign shifts</DialogTitle>
            <DialogDescription>
              Sets the same shift for every chosen person on every day in the range. Existing entries
              are replaced.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit} className="space-y-4">
            <div className="flex flex-col gap-1.5">
              <Label>Staff</Label>
              <StaffChecklist
                staff={staff}
                selected={values.staffIds}
                onChange={(ids) => form.setValue("staffIds", ids, { shouldDirty: true, shouldValidate: true })}
              />
              {errors.staffIds && <p role="alert" className="mt-1.5 text-sm text-destructive">{errors.staffIds.message}</p>}
            </div>
            <div className="grid gap-4 sm:grid-cols-2">
              <div className="flex flex-col gap-1.5">
                <Label htmlFor="bulk-from">From</Label>
                <ControlledDatePicker id="bulk-from" control={form.control} name="fromDate" />
              </div>
              <div className="flex flex-col gap-1.5">
                <Label htmlFor="bulk-to">To</Label>
                <ControlledDatePicker id="bulk-to" control={form.control} name="toDate" />
                {errors.toDate && <p role="alert" className="mt-1.5 text-sm text-destructive">{errors.toDate.message}</p>}
              </div>
            </div>
            <ShiftInputs
              idPrefix="bulk"
              value={values}
              onChange={(next) => {
                form.setValue("shiftType", next.shiftType, { shouldDirty: true });
                form.setValue("startTime", next.startTime, { shouldDirty: true });
                form.setValue("endTime", next.endTime, { shouldDirty: true });
              }}
              error={errors.startTime?.message}
            />
            <p className="rounded-md border bg-muted/50 px-3 py-2 text-sm" aria-live="polite">
              This will set <span className="tabular font-medium">{total}</span> roster{" "}
              {total === 1 ? "entry" : "entries"}.
            </p>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={bulk.isPending} disabled={total === 0}>
                Confirm and apply
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
