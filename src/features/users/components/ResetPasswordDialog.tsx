import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { useResetUserPassword } from "../hooks/useUsers";
import { resetUserPasswordFormSchema, type ResetUserPasswordFormValues, type User } from "../schemas/userSchema";
import { FormMessage, FormErrorBanner } from "@/shared/components/ui/form";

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

  const guard = useDirtyGuard(form, onOpenChange);

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent size="sm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Reset password</DialogTitle>
            <DialogDescription>Set a new password for {user.fullName}. Share it with them securely.</DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={reset} />
              <div className="space-y-2">
                <Label htmlFor="reset-password">New password (min. 8)</Label>
                <Input id="reset-password" type="password" autoComplete="new-password" {...register("password")} />
                {formState.errors.password && <FormMessage>{formState.errors.password.message}</FormMessage>}
              </div>
              <div className="space-y-2">
                <Label htmlFor="reset-confirm">Confirm password</Label>
                <Input id="reset-confirm" type="password" autoComplete="new-password" {...register("confirmPassword")} />
                {formState.errors.confirmPassword && <FormMessage>{formState.errors.confirmPassword.message}</FormMessage>}
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={reset.isPending}>{reset.isPending ? "Saving…" : "Reset password"}</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
