import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { useResetUserPassword } from "../hooks/useUsers";
import { resetUserPasswordFormSchema, type ResetUserPasswordFormValues, type User } from "../schemas/userSchema";

export function ResetPasswordDialog({ user, onOpenChange }: { user: User; onOpenChange: () => void }) {
  const reset = useResetUserPassword();
  const form = useForm<ResetUserPasswordFormValues>({
    resolver: zodResolver(resetUserPasswordFormSchema),
    defaultValues: { password: "", confirmPassword: "" },
  });
  const { register, formState } = form;

  const onSubmit = form.handleSubmit((values) =>
    reset.mutate(
      { id: user.id, input: { password: values.password } },
      {
        onSuccess: () => {
          toast.success(`Password reset for ${user.username}`);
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
          <DialogTitle>Reset password</DialogTitle>
          <DialogDescription>Set a new password for {user.fullName}. Share it with them securely.</DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="reset-password">New password (min. 8)</Label>
            <Input id="reset-password" type="password" autoComplete="new-password" {...register("password")} />
            {formState.errors.password && <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.password.message}</p>}
          </div>
          <div className="space-y-2">
            <Label htmlFor="reset-confirm">Confirm password</Label>
            <Input id="reset-confirm" type="password" autoComplete="new-password" {...register("confirmPassword")} />
            {formState.errors.confirmPassword && <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.confirmPassword.message}</p>}
          </div>
          <DialogFooter>
            <DialogClose asChild><Button type="button" variant="outline">Cancel</Button></DialogClose>
            <Button type="submit" loading={reset.isPending}>{reset.isPending ? "Saving…" : "Reset password"}</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
