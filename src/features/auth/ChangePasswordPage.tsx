import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { AuthShell } from "./components/AuthShell";
import { useChangePassword, useLogout } from "./hooks/useAuth";
import {
  changePasswordFormSchema,
  type ChangePasswordFormValues,
} from "./schemas/authSchema";
import { FormMessage } from "@/shared/components/ui/form";

export default function ChangePasswordPage() {
  const navigate = useNavigate();
  const change = useChangePassword();
  const logout = useLogout();
  const form = useForm<ChangePasswordFormValues>({
    resolver: zodResolver(changePasswordFormSchema),
    defaultValues: {
      currentPassword: "",
      newPassword: "",
      confirmPassword: "",
    },
  });
  const { register, formState } = form;

  const onSubmit = form.handleSubmit((values) =>
    change.mutate(
      {
        currentPassword: values.currentPassword,
        newPassword: values.newPassword,
      },
      {
        onSuccess: () => {
          toast.success("Password updated. Sign in again with your new password.");
          navigate("/login", { replace: true });
        },
        onError: (error) => toast.error(error.message),
      }
    )
  );

  return (
    <AuthShell
      title="Choose a new password"
      description="Your administrator asked you to set a new password before continuing."
    >
      <form onSubmit={onSubmit} className="space-y-4">
        <div className="space-y-2">
          <Label htmlFor="current-password">Current password</Label>
          <Input id="current-password" type="password" autoComplete="current-password" {...register("currentPassword")} />
          {formState.errors.currentPassword && (
            <FormMessage>{formState.errors.currentPassword.message}</FormMessage>
          )}
        </div>
        <div className="space-y-2">
          <Label htmlFor="new-password">New password (min. 8 characters)</Label>
          <Input id="new-password" type="password" autoComplete="new-password" {...register("newPassword")} />
          {formState.errors.newPassword && (
            <FormMessage>{formState.errors.newPassword.message}</FormMessage>
          )}
        </div>
        <div className="space-y-2">
          <Label htmlFor="confirm-password">Confirm new password</Label>
          <Input id="confirm-password" type="password" autoComplete="new-password" {...register("confirmPassword")} />
          {formState.errors.confirmPassword && (
            <FormMessage>{formState.errors.confirmPassword.message}</FormMessage>
          )}
        </div>
        <Button type="submit" className="w-full" loading={change.isPending}>
          {change.isPending ? "Saving…" : "Save new password"}
        </Button>
      </form>
      <Button
        type="button"
        variant="ghost"
        className="w-full"
        onClick={() =>
          logout.mutate(undefined, {
            onSuccess: () => navigate("/login", { replace: true }),
            onError: (error) => toast.error(error.message),
          })
        }
      >
        Sign out
      </Button>
    </AuthShell>
  );
}
