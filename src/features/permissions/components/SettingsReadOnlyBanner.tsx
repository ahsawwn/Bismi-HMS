import { Lock } from "lucide-react";

import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { usePermission } from "../hooks/usePermission";

/** Shown across Settings when the user may look but not change anything. */
export function SettingsReadOnlyBanner() {
  const { allowed, loading } = usePermission("manage_settings");
  if (allowed || loading) return null;
  return (
    <Alert>
      <Lock />
      <AlertTitle>Read-only</AlertTitle>
      <AlertDescription>You don&apos;t have permission to change settings.</AlertDescription>
    </Alert>
  );
}
