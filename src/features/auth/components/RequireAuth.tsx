import { Navigate, Outlet, useLocation } from "react-router-dom";
import { RefreshCw } from "lucide-react";

import { ChangeServerLink } from "@/features/connect/components/ChangeServerLink";
import { Button } from "@/shared/components/ui/button";
import { useAuth } from "../providers/AuthProvider";
import { PhoneOnlyNotice } from "./PhoneOnlyNotice";

export function RequireAuth() {
  const auth = useAuth();
  const location = useLocation();

  if (auth.isError) {
    return (
      <div className="flex min-h-screen flex-col items-center justify-center gap-4 p-6 text-center">
        <p className="text-sm text-muted-foreground">{auth.error?.message ?? "Unable to check session"}</p>
        <Button variant="outline" onClick={auth.refetch}>
          <RefreshCw /> Try again
        </Button>
        <ChangeServerLink />
      </div>
    );
  }

  if (!auth.hasUsers) return <Navigate to="/setup" replace />;
  if (!auth.user) return <Navigate to="/login" replace state={{ from: location.pathname }} />;
  if (auth.mustChangePassword && location.pathname !== "/change-password") {
    return <Navigate to="/change-password" replace />;
  }
  // Nurses and cleaners work on the phone app only; the desktop has no screens for them.
  if ((auth.user.role === "nurse" || auth.user.role === "cleaner") && location.pathname !== "/change-password") {
    return <PhoneOnlyNotice />;
  }

  return <Outlet />;
}
