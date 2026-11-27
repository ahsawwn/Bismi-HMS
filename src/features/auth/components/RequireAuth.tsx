import { Navigate, Outlet, useLocation } from "react-router-dom";
import { RefreshCw } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { useAuth } from "../providers/AuthProvider";

export function RequireAuth() {
  const auth = useAuth();
  const location = useLocation();

  if (auth.isPending) {
    return (
      <div className="flex min-h-screen items-center justify-center text-sm text-muted-foreground">
        Checking session…
      </div>
    );
  }

  if (auth.isError) {
    return (
      <div className="flex min-h-screen flex-col items-center justify-center gap-4 p-6 text-center">
        <p className="text-sm text-muted-foreground">{auth.error?.message ?? "Unable to check session"}</p>
        <Button variant="outline" onClick={auth.refetch}>
          <RefreshCw /> Try again
        </Button>
      </div>
    );
  }

  if (!auth.hasUsers) return <Navigate to="/setup" replace />;
  if (!auth.user) return <Navigate to="/login" replace state={{ from: location.pathname }} />;
  if (auth.mustChangePassword && location.pathname !== "/change-password") {
    return <Navigate to="/change-password" replace />;
  }

  return <Outlet />;
}
