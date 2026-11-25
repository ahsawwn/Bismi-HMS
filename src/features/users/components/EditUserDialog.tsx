import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useUpdateUser } from "../hooks/useUsers";
import { updateUserSchema, type UpdateUserInput, type User } from "../schemas/userSchema";
import { RoleSelect } from "./RoleSelect";

function toValues(user: User): UpdateUserInput {
  return { fullName: user.fullName, role: user.role, active: user.active };
}

export function EditUserDialog({ user, onOpenChange }: { user: User; onOpenChange: () => void }) {
  const updateUser = useUpdateUser();
  const form = useForm<UpdateUserInput>({
    resolver: zodResolver(updateUserSchema),
    defaultValues: toValues(user),
  });
  const { register, control } = form;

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
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label>Role</Label>
              <Controller
                control={control}
                name="role"
                render={({ field }) => <RoleSelect value={field.value} onChange={field.onChange} />}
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
          <DialogFooter>
            <DialogClose asChild><Button type="button" variant="outline">Cancel</Button></DialogClose>
            <Button type="submit" disabled={updateUser.isPending}>Save changes</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
