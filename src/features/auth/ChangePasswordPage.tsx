import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { FormMessage } from "@/shared/components/ui/form";
import { AuthShell } from "./components/AuthShell";
import { useChangePassword, useLogout } from "./hooks/useAuth";
import { landingPathForRole } from "./lib/roles";
import { useAuth } from "./providers/AuthProvider";
import {
  changePasswordFormSchema,
  type ChangePasswordFormValues,
} from "./schemas/authSchema";

export default function ChangePasswordPage() {
  const navigate = useNavigate();
  const auth = useAuth();
  const forced = auth.mustChangePassword;
  const change = useChangePassword();
  const logout = useLogout();
  const form = useForm<ChangePasswordFormValues>({
    resolver: zodResolver(changePasswordFormSchema),
    defaultValues: { currentPassword: "", newPassword: "", confirmPassword: "" },
  });
  const { register, formState } = form;

  const onSubmit = form.handleSubmit((values) => {
    if (!auth.user) return;
    change.mutate(
      {
        username: auth.user.username,
        currentPassword: values.currentPassword,
        newPassword: values.newPassword,
      },
      {
        onSuccess: (user) => {
          toast.success("Password updated");
          navigate(landingPathForRole(user.role), { replace: true });
        },
        onError: (error) => toast.error(error.message),
      },
    );
  });

  return (
    <AuthShell
      title={forced ? "Change your password" : "Choose a new password"}
      description={
        forced
          ? "You must change your password before continuing."
          : "Enter your current password, then choose a new one. Other devices will be signed out."
      }
    >
      <form onSubmit={onSubmit} className="space-y-4">
        <div className="space-y-2">
          <Label htmlFor="current-password">Current password</Label>
          <Input id="current-password" type="password" autoComplete="current-password" autoFocus {...register("currentPassword")} />
          {formState.errors.currentPassword && (
            <FormMessage>{formState.errors.currentPassword.message}</FormMessage>
          )}
        </div>
        <div className="space-y-2">
          <Label htmlFor="new-password">New password</Label>
          <Input id="new-password" type="password" autoComplete="new-password" {...register("newPassword")} />
          <p className="text-xs text-muted-foreground">At least 8 characters, with a letter and a digit, no spaces.</p>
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
      {forced ? (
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
      ) : (
        <Button type="button" variant="ghost" className="w-full" onClick={() => navigate(-1)}>
          Cancel
        </Button>
      )}
    </AuthShell>
  );
}
