import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/shared/components/ui/dialog";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, moneyInputOptions } from "@/shared/components/ui/money-input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useCreateStaff } from "../hooks/useStaff";
import { createStaffSchema, STAFF_ROLES, type CreateStaffInput } from "../schemas/staffSchema";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import { FieldError, FormErrorBanner } from "@/shared/components/ui/form";
import { StaffWardField } from "./StaffWardField";

const defaults: CreateStaffInput = {
  name: "",
  role: "nurse",
  phone: null,
  monthlySalaryPaise: 0,
  joinedOn: null,
  notes: null,
  assignedWardId: null,
};


const emptyToNull = (value: unknown) => (value === "" || value === null || value === undefined ? null : String(value));

export function AddStaffDialog() {
  const [open, setOpen] = useState(false);
  const createStaff = useCreateStaff();
  const form = useForm<CreateStaffInput>({
    resolver: zodResolver(createStaffSchema),
    defaultValues: defaults,
  });

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset(defaults);
      createStaff.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) =>
    createStaff.mutate(values, {
      onSuccess: () => {
        toast.success("Staff member added");
        handleOpenChange(false);
      },
      onError: (error) => toast.error(error.message),
    })
  );

  const guard = useDirtyGuard(form, () => handleOpenChange(false));

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        <DialogTrigger asChild>
          <Button size="sm"><Plus /> Add staff</Button>
        </DialogTrigger>
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Add staff member</DialogTitle>
            <DialogDescription>
              Staff are separate from the doctor catalog. They can be paid through Payroll.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={createStaff} />
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="staff-name">Name</Label>
                  <Input id="staff-name" placeholder="e.g. Fatima Khan" {...form.register("name")} />
                  <FieldError message={form.formState.errors.name?.message} />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="staff-role">Role</Label>
                  <Controller
                    control={form.control}
                    name="role"
                    render={({ field }) => (
                      <Select value={field.value} onValueChange={field.onChange}>
                        <SelectTrigger id="staff-role"><SelectValue /></SelectTrigger>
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
              <StaffWardField control={form.control} id="staff-ward" />
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="staff-phone">Phone (optional)</Label>
                  <Input id="staff-phone" inputMode="tel" {...form.register("phone", { setValueAs: emptyToNull })} />
                  <FieldError message={form.formState.errors.phone?.message} />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="staff-joined">Joined on (optional)</Label>
                  <ControlledDatePicker id="staff-joined" control={form.control} name="joinedOn" maxDate="today" yearDropdown clearable />
                  <FieldError message={form.formState.errors.joinedOn?.message} />
                </div>
              </div>
              <div className="space-y-2">
                <Label htmlFor="staff-salary">Monthly salary (PKR)</Label>
                <MoneyInput id="staff-salary" {...form.register("monthlySalaryPaise", moneyInputOptions())} />
                <FieldError message={form.formState.errors.monthlySalaryPaise?.message} />
              </div>
              <div className="space-y-2">
                <Label htmlFor="staff-notes">Notes (optional)</Label>
                <Input id="staff-notes" {...form.register("notes", { setValueAs: emptyToNull })} />
                <FieldError message={form.formState.errors.notes?.message} />
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={createStaff.isPending}>
                {createStaff.isPending ? "Saving…" : "Add staff"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
