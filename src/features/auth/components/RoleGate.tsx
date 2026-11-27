import type { ReactNode } from "react";
import { Navigate, useLocation } from "react-router-dom";
import { ShieldX } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { canAccess, roleLabel, rolesForPath } from "../lib/roles";
import { useAuth } from "../providers/AuthProvider";

interface RoleGateProps {
  children: ReactNode;
  /** Override the current pathname, e.g. when guarding a layout route. */
  path?: string;
}

export function RoleGate({ children, path }: RoleGateProps) {
  const { user } = useAuth();
  const location = useLocation();
  const allowed = rolesForPath(path ?? location.pathname);

  if (!user) return <Navigate to="/login" replace state={{ from: location.pathname }} />;
  if (canAccess(user.role, allowed)) return <>{children}</>;

  return (
    <div className="flex min-h-screen flex-col items-center justify-center gap-4 p-6 text-center">
      <div className="rounded-full bg-destructive/10 p-4 text-destructive">
        <ShieldX className="size-7" aria-hidden="true" />
      </div>
      <div className="space-y-1">
        <h1 className="text-lg font-semibold">Access restricted</h1>
        <p className="max-w-sm text-sm text-muted-foreground">
          The {roleLabel(user.role)} role cannot open this area. Ask an administrator if you need access.
        </p>
      </div>
      <Button variant="outline" asChild>
        <a href="/">Return to visits</a>
      </Button>
    </div>
  );
}
