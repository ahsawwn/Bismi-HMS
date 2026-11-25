import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Navigate, useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { AuthShell } from "./components/AuthShell";
import { useAuthStatus, useLogin } from "./hooks/useAuth";
import { loginSchema, type LoginInput } from "./schemas/authSchema";

export default function LoginPage() {
  const auth = useAuthStatus();
  const navigate = useNavigate();
  const login = useLogin();
  const form = useForm<LoginInput>({
    resolver: zodResolver(loginSchema),
    defaultValues: { username: "", password: "" },
  });
  const { register, formState } = form;

  if (auth.isPending) {
    return <div className="flex min-h-screen items-center justify-center text-sm text-muted-foreground">Loading…</div>;
  }
  if (auth.isError || !auth.data) {
    return <div className="flex min-h-screen items-center justify-center text-sm text-destructive">{auth.error?.message ?? "Unable to load session"}</div>;
  }
  if (!auth.data.hasUsers) return <Navigate to="/setup" replace />;
  if (auth.data.currentUser) return <Navigate to="/" replace />;

  const onSubmit = form.handleSubmit((values) =>
    login.mutate(values, {
      onSuccess: () => navigate("/", { replace: true }),
      onError: (error) => toast.error(error.message),
    })
  );

  return (
    <AuthShell title="Welcome back" description="Sign in to continue to the hospital desk.">
      <form onSubmit={onSubmit} className="space-y-4">
        <div className="space-y-2">
          <Label htmlFor="login-username">Username</Label>
          <Input id="login-username" autoComplete="username" {...register("username")} />
          {formState.errors.username && (
            <p role="alert" className="text-xs text-destructive">{formState.errors.username.message}</p>
          )}
        </div>
        <div className="space-y-2">
          <Label htmlFor="login-password">Password</Label>
          <Input id="login-password" type="password" autoComplete="current-password" {...register("password")} />
          {formState.errors.password && (
            <p role="alert" className="text-xs text-destructive">{formState.errors.password.message}</p>
          )}
        </div>
        <Button type="submit" className="w-full" disabled={login.isPending}>
          {login.isPending ? "Signing in…" : "Sign in"}
        </Button>
      </form>
    </AuthShell>
  );
}
