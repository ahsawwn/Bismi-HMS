import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import { Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { Label } from "@/shared/components/ui/label";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useBulkAssignRoster } from "../hooks/useRoster";
import { dayCount, SHIFT_DEFAULT_TIMES } from "../lib/week";
import { bulkAssignSchema, type BulkAssignInput, type StaffRoster } from "../schemas/rosterSchema";
import { ShiftInputs } from "./ShiftInputs";
import { StaffChecklist } from "./StaffChecklist";
import { FormMessage, FormErrorBanner } from "@/shared/components/ui/form";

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
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Bulk assign shifts</DialogTitle>
            <DialogDescription>
              Sets the same shift for every chosen person on every day in the range. Existing entries
              are replaced.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={bulk} />
              <div className="flex flex-col gap-1.5">
                <Label>Staff</Label>
                <StaffChecklist
                  staff={staff}
                  selected={values.staffIds}
                  onChange={(ids) => form.setValue("staffIds", ids, { shouldDirty: true, shouldValidate: true })}
                />
                {errors.staffIds && <FormMessage>{errors.staffIds.message}</FormMessage>}
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="flex flex-col gap-1.5">
                  <Label htmlFor="bulk-from">From</Label>
                  <ControlledDatePicker id="bulk-from" control={form.control} name="fromDate" />
                </div>
                <div className="flex flex-col gap-1.5">
                  <Label htmlFor="bulk-to">To</Label>
                  <ControlledDatePicker id="bulk-to" control={form.control} name="toDate" />
                  {errors.toDate && <FormMessage>{errors.toDate.message}</FormMessage>}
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
            </DialogBody>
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
