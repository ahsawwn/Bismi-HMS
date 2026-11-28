import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Navigate, useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { AuthShell } from "./components/AuthShell";
import { useAuthStatus, useSetupAdmin } from "./hooks/useAuth";
import {
  setupAdminFormSchema,
  type SetupAdminFormValues,
} from "./schemas/authSchema";

export default function SetupPage() {
  const auth = useAuthStatus();
  const navigate = useNavigate();
  const setup = useSetupAdmin();
  const form = useForm<SetupAdminFormValues>({
    resolver: zodResolver(setupAdminFormSchema),
    defaultValues: {
      username: "",
      fullName: "",
      password: "",
      confirmPassword: "",
    },
  });
  const { register, formState } = form;

  if (auth.isPending) {
    return <div className="flex min-h-screen items-center justify-center text-sm text-muted-foreground">Loading…</div>;
  }
  if (auth.isError || !auth.data) {
    return <div className="flex min-h-screen items-center justify-center text-sm text-destructive">{auth.error?.message ?? "Unable to load setup status"}</div>;
  }
  if (auth.data.hasUsers) return <Navigate to="/login" replace />;

  const onSubmit = form.handleSubmit((values) =>
    setup.mutate(
      {
        username: values.username,
        fullName: values.fullName,
        password: values.password,
      },
      {
        onSuccess: () => {
          toast.success("Administrator account created");
          navigate("/", { replace: true });
        },
        onError: (error) => toast.error(error.message),
      }
    )
  );

  return (
    <AuthShell
      title="Set up Bismi Complex"
      description="Create the first administrator account. You can add staff later under Settings."
    >
      <form onSubmit={onSubmit} className="space-y-4">
        <div className="space-y-2">
          <Label htmlFor="setup-username">Username</Label>
          <Input id="setup-username" autoComplete="username" autoFocus {...register("username")} />
          {formState.errors.username && (
            <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.username.message}</p>
          )}
        </div>
        <div className="space-y-2">
          <Label htmlFor="setup-name">Full name</Label>
          <Input id="setup-name" autoComplete="name" {...register("fullName")} />
          {formState.errors.fullName && (
            <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.fullName.message}</p>
          )}
        </div>
        <div className="space-y-2">
          <Label htmlFor="setup-password">Password (min. 8 characters)</Label>
          <Input id="setup-password" type="password" autoComplete="new-password" {...register("password")} />
          {formState.errors.password && (
            <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.password.message}</p>
          )}
        </div>
        <div className="space-y-2">
          <Label htmlFor="setup-confirm">Confirm password</Label>
          <Input id="setup-confirm" type="password" autoComplete="new-password" {...register("confirmPassword")} />
          {formState.errors.confirmPassword && (
            <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.confirmPassword.message}</p>
          )}
        </div>
        <Button type="submit" className="w-full" loading={setup.isPending}>
          {setup.isPending ? "Creating…" : "Create administrator"}
        </Button>
      </form>
    </AuthShell>
  );
}
