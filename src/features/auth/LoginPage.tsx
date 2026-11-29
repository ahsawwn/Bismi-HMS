import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Navigate, useLocation, useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { ChangeServerLink } from "@/features/connect/components/ChangeServerLink";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { AuthShell } from "./components/AuthShell";
import { useLogin } from "./hooks/useAuth";
import type { SessionUser } from "./schemas/authSchema";
import { safeDestination } from "./lib/roles";
import { useAuth } from "./providers/AuthProvider";
import { loginSchema, type LoginInput } from "./schemas/authSchema";

export default function LoginPage() {
  const auth = useAuth();
  const navigate = useNavigate();
  const location = useLocation();
  const login = useLogin();
  const form = useForm<LoginInput>({
    resolver: zodResolver(loginSchema),
    defaultValues: { username: "", password: "" },
  });
  const { register, formState } = form;
  const requested = (location.state as { from?: string } | null)?.from;

  if (auth.isError) {
    return (
      <div className="flex min-h-screen flex-col items-center justify-center gap-4 p-6 text-center">
        <p className="text-sm text-destructive">{auth.error?.message ?? "Unable to load session"}</p>
        <Button variant="outline" onClick={auth.refetch}>Try again</Button>
        <ChangeServerLink />
      </div>
    );
  }
  if (!auth.hasUsers) return <Navigate to="/setup" replace />;
  if (auth.user) return <Navigate to={safeDestination(auth.user.role, requested)} replace />;

  const onSubmit = form.handleSubmit((values) =>
    login.mutate(values, {
      onSuccess: (user: SessionUser) =>
        navigate(safeDestination(user.role, requested), { replace: true }),
      onError: (error) => toast.error(error.message),
    })
  );

  return (
    <AuthShell title="Welcome back" description="Sign in to continue to the hospital desk.">
      <form onSubmit={onSubmit} className="space-y-4">
        <div className="space-y-2">
          <Label htmlFor="login-username">Username</Label>
          <Input id="login-username" autoComplete="username" autoFocus {...register("username")} />
          {formState.errors.username && (
            <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.username.message}</p>
          )}
        </div>
        <div className="space-y-2">
          <Label htmlFor="login-password">Password</Label>
          <Input id="login-password" type="password" autoComplete="current-password" {...register("password")} />
          {formState.errors.password && (
            <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.password.message}</p>
          )}
        </div>
        <Button type="submit" className="w-full" loading={login.isPending}>
          {login.isPending ? "Signing in…" : "Sign in"}
        </Button>
        <ChangeServerLink className="w-full" />
      </form>
    </AuthShell>
  );
}
