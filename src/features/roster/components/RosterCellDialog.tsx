import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { format, parseISO } from "date-fns";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useDeleteRosterEntry, useSaveRosterEntry } from "../hooks/useRoster";
import { SHIFT_DEFAULT_TIMES } from "../lib/week";
import { shiftFieldsSchema, type RosterEntry, type ShiftFields } from "../schemas/rosterSchema";
import { ShiftInputs } from "./ShiftInputs";

export interface RosterCell {
  staffId: number;
  staffName: string;
  hasAccount: boolean;
  date: string;
  entry: RosterEntry | null;
}

function initial(entry: RosterEntry | null): ShiftFields {
  if (entry) {
    const { shiftType, startTime, endTime, notes } = entry;
    return { shiftType, startTime, endTime, notes };
  }
  const [startTime, endTime] = SHIFT_DEFAULT_TIMES.morning ?? [null, null];
  return { shiftType: "morning", startTime, endTime, notes: null };
}

export function RosterCellDialog({ cell, canDelete, onClose }: { cell: RosterCell; canDelete: boolean; onClose: () => void }) {
  const save = useSaveRosterEntry();
  const remove = useDeleteRosterEntry();
  const form = useForm<ShiftFields>({ resolver: zodResolver(shiftFieldsSchema), defaultValues: initial(cell.entry) });
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const values = form.watch();

  const onSubmit = form.handleSubmit((fields) =>
    save.mutate(
      { ...fields, staffId: cell.staffId, rosterDate: cell.date },
      {
        onSuccess: () => {
          toast.success(cell.hasAccount ? "Roster saved — staff member notified" : "Roster saved");
          onClose();
        },
        onError: (error) => toast.error(error.message),
      },
    ),
  );

  const onDelete = () =>
    cell.entry &&
    remove.mutate(cell.entry.id, {
      onSuccess: () => {
        toast.success("Roster entry cleared");
        onClose();
      },
      onError: (error) => toast.error(error.message),
    });

  return (
    <>
      <Dialog open onOpenChange={(open) => !open && guard.requestClose()}>
        <DialogContent size="sm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{cell.staffName}</DialogTitle>
            <DialogDescription>
              {format(parseISO(cell.date), "EEEE d MMMM yyyy")}
              {!cell.hasAccount && " · no linked user account, so no notification will be sent"}
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={[save, remove]} />
              <ShiftInputs
                idPrefix="cell"
                value={values}
                onChange={(next) => {
                  form.setValue("shiftType", next.shiftType, { shouldDirty: true });
                  form.setValue("startTime", next.startTime, { shouldDirty: true });
                  form.setValue("endTime", next.endTime, { shouldDirty: true });
                }}
                error={form.formState.errors.startTime?.message ?? form.formState.errors.endTime?.message}
              />
              <div className="flex flex-col gap-1.5">
                <Label htmlFor="cell-notes">Notes</Label>
                <Input
                  id="cell-notes"
                  placeholder="e.g. Covering ward B"
                  {...form.register("notes", { setValueAs: (v) => (v === "" ? null : v) })}
                />
              </div>
            </DialogBody>
            <DialogFooter className="gap-2">
              {canDelete && cell.entry && (
                <Button type="button" variant="ghost" className="mr-auto text-destructive" onClick={onDelete} loading={remove.isPending}>
                  Clear entry
                </Button>
              )}
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={save.isPending}>Save</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
