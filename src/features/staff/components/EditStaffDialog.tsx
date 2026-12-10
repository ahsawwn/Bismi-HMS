import { Controller, useForm, type Control } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useUpdateStaff } from "../hooks/useStaff";
import { STAFF_ROLES, updateStaffSchema, type CreateStaffInput, type Staff, type UpdateStaffInput } from "../schemas/staffSchema";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import { FieldError, FormErrorBanner } from "@/shared/components/ui/form";
import { StaffWardField } from "./StaffWardField";
import { StaffCompensationFields } from "@/features/earnings/components/StaffCompensationFields";

function toValues(staff: Staff): UpdateStaffInput {
  return {
    name: staff.name,
    role: staff.role,
    phone: staff.phone,
    monthlySalaryPaise: staff.monthlySalaryPaise,
    joinedOn: staff.joinedOn,
    active: staff.active,
    notes: staff.notes,
    assignedWardId: staff.assignedWardId,
  };
}


const emptyToNull = (value: unknown) => (value === "" || value === null || value === undefined ? null : String(value));

export function EditStaffDialog({ staff, onOpenChange }: { staff: Staff; onOpenChange: () => void }) {
  const updateStaff = useUpdateStaff();
  const form = useForm<UpdateStaffInput>({
    resolver: zodResolver(updateStaffSchema),
    defaultValues: toValues(staff),
  });

  const onSubmit = form.handleSubmit((values) =>
    updateStaff.mutate(
      { id: staff.id, input: values },
      {
        onSuccess: () => {
          toast.success("Staff member updated");
          onOpenChange();
        },
        onError: (error) => toast.error(error.message),
      }
    )
  );

  const guard = useDirtyGuard(form, onOpenChange);

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Edit staff member</DialogTitle>
            <DialogDescription>
              Salary changes apply to future payroll months, not past payments.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={updateStaff} />
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="edit-staff-name">Name</Label>
                  <Input id="edit-staff-name" {...form.register("name")} />
                  <FieldError message={form.formState.errors.name?.message} />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="edit-staff-role">Role</Label>
                  <Controller
                    control={form.control}
                    name="role"
                    render={({ field }) => (
                      <Select value={field.value} onValueChange={field.onChange}>
                        <SelectTrigger id="edit-staff-role"><SelectValue /></SelectTrigger>
                        <SelectContent>
                          {STAFF_ROLES.map((role) => (
                            <SelectItem key={role} value={role}>
                              {role.charAt(0).toUpperCase() + role.slice(1)}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    )}
                  />
                  <FieldError message={form.formState.errors.role?.message} />
                </div>
              </div>
              <StaffWardField control={form.control as unknown as Control<CreateStaffInput>} id="edit-staff-ward" />
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="edit-staff-phone">Phone</Label>
                  <Input id="edit-staff-phone" inputMode="tel" {...form.register("phone", { setValueAs: emptyToNull })} />
                  <FieldError message={form.formState.errors.phone?.message} />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="edit-staff-joined">Joined on</Label>
                  <ControlledDatePicker id="edit-staff-joined" control={form.control} name="joinedOn" maxDate="today" yearDropdown clearable />
                  <FieldError message={form.formState.errors.joinedOn?.message} />
                </div>
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="edit-staff-salary">Monthly salary (PKR)</Label>
                  <Controller
                    control={form.control}
                    name="monthlySalaryPaise"
                    render={({ field }) => (
                      <ControlledMoneyInput
                        id="edit-staff-salary"
                        value={field.value}
                        onChange={field.onChange}
                      />
                    )}
                  />
                  <FieldError message={form.formState.errors.monthlySalaryPaise?.message} />
                </div>
                <div className="space-y-2">
                  <Label>Status</Label>
                  <Controller
                    control={form.control}
                    name="active"
                    render={({ field }) => (
                      <Select value={String(field.value)} onValueChange={(value) => field.onChange(value === "true")}>
                        <SelectTrigger><SelectValue /></SelectTrigger>
                        <SelectContent>
                          <SelectItem value="true">Active</SelectItem>
                          <SelectItem value="false">Inactive</SelectItem>
                        </SelectContent>
                      </Select>
                    )}
                  />
                </div>
              </div>
              <div className="space-y-2">
                <Label htmlFor="edit-staff-notes">Notes</Label>
                <Input id="edit-staff-notes" {...form.register("notes", { setValueAs: emptyToNull })} />
                <FieldError message={form.formState.errors.notes?.message} />
              </div>
              <StaffCompensationFields staffId={staff.id} role={staff.role} />
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={updateStaff.isPending}>
                {updateStaff.isPending ? "Saving…" : "Save changes"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
