import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { useDoctors } from "@/features/doctors/hooks/useDoctors";
import { useStaff } from "@/features/staff/hooks/useStaff";
import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useUpdateUser } from "../hooks/useUsers";
import { updateUserSchema, type UpdateUserInput, type User } from "../schemas/userSchema";
import { LinkedSelect } from "./LinkedSelect";
import { RoleSelect } from "./RoleSelect";

function toValues(user: User): UpdateUserInput {
  return {
    fullName: user.fullName,
    roleCode: user.roleCode,
    roleProfile: user.role,
    active: user.active,
    staffId: user.staffId ?? null,
    doctorId: user.doctorId ?? null,
  };
}

export function EditUserDialog({ user, onOpenChange }: { user: User; onOpenChange: () => void }) {
  const updateUser = useUpdateUser();
  const doctors = useDoctors();
  const staff = useStaff();
  const form = useForm<UpdateUserInput>({
    resolver: zodResolver(updateUserSchema),
    defaultValues: toValues(user),
  });
  const { register, control, formState, setValue, watch } = form;
  const roleProfile = watch("roleProfile");

  const onSubmit = form.handleSubmit((values) =>
    updateUser.mutate(
      { id: user.id, input: values },
      {
        onSuccess: () => {
          toast.success("User updated");
          onOpenChange();
        },
        onError: (error) => toast.error(error.message),
      }
    )
  );

  return (
    <Dialog open onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Edit user</DialogTitle>
          <DialogDescription>Changing a role takes effect on the next action.</DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="edit-user-name">Full name</Label>
            <Input id="edit-user-name" {...register("fullName")} />
            {formState.errors.fullName && <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.fullName.message}</p>}
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label>Role</Label>
              <Controller
                control={control}
                name="roleCode"
                render={({ field }) => (
                  <RoleSelect
                    value={field.value}
                    onChange={(role) => {
                      field.onChange(role.code);
                      setValue("roleProfile", role.profile);
                      if (role.profile !== "doctor") setValue("doctorId", null);
                    }}
                  />
                )}
              />
            </div>
            <div className="space-y-2">
              <Label>Status</Label>
              <Controller
                control={control}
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
          {roleProfile === "doctor" && (
            <LinkedSelect
              label="Doctor account"
              placeholder="Choose doctor"
              value={watch("doctorId")}
              items={(doctors.data ?? []).filter((doctor) => doctor.active).map((doctor) => ({ id: doctor.id, label: doctor.name }))}
              onChange={(value) => setValue("doctorId", value, { shouldValidate: true })}
              error={formState.errors.doctorId?.message}
            />
          )}
          <LinkedSelect
            label="Linked staff (optional)"
            placeholder="No staff link"
            value={watch("staffId")}
            items={(staff.data ?? []).filter((member) => member.active).map((member) => ({ id: member.id, label: `${member.name} · ${member.role}` }))}
            onChange={(value) => setValue("staffId", value)}
            allowNone
          />
          <DialogFooter>
            <DialogClose asChild><Button type="button" variant="outline">Cancel</Button></DialogClose>
            <Button type="submit" loading={updateUser.isPending}>Save changes</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
