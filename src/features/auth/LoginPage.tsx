import { useForm } from "react-hook-form";
import { UserRound } from "lucide-react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Navigate, useLocation, useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { ChangeServerLink } from "@/features/connect/components/ChangeServerLink";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { AuthShell } from "./components/AuthShell";
import { PasswordInput } from "./components/PasswordInput";
import { useLogin } from "./hooks/useAuth";
import type { SessionUser } from "./schemas/authSchema";
import { safeDestination } from "./lib/roles";
import { useAuth } from "./providers/AuthProvider";
import { loginSchema, type LoginInput } from "./schemas/authSchema";
import { FormMessage } from "@/shared/components/ui/form";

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
    <AuthShell title="Welcome back" description="Sign in with your staff account.">
      <form onSubmit={onSubmit} className="space-y-5">
        <div className="space-y-2">
          <Label htmlFor="login-username">Username</Label>
          <div className="relative">
            <UserRound
              className="pointer-events-none absolute top-1/2 left-3.5 size-4.5 -translate-y-1/2 text-muted-foreground"
              aria-hidden="true"
            />
            <Input
              id="login-username"
              autoComplete="username"
              autoCapitalize="none"
              autoCorrect="off"
              spellCheck={false}
              autoFocus
              className="h-12 pl-11"
              {...register("username")}
            />
          </div>
          {formState.errors.username && (
            <FormMessage>{formState.errors.username.message}</FormMessage>
          )}
        </div>
        <div className="space-y-2">
          <Label htmlFor="login-password">Password</Label>
          <PasswordInput id="login-password" autoComplete="current-password" {...register("password")} />
          {formState.errors.password && (
            <FormMessage>{formState.errors.password.message}</FormMessage>
          )}
        </div>
        <Button type="submit" className="h-12 w-full text-base" loading={login.isPending}>
          {login.isPending ? "Signing in…" : "Sign in"}
        </Button>
        <ChangeServerLink className="w-full" />
      </form>
    </AuthShell>
  );
}
