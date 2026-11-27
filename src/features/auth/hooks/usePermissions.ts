import { canPrintPackets, canViewBilling } from "../lib/permissions";
import { useAuth } from "../providers/AuthProvider";

export function usePermissions() {
  const { user } = useAuth();
  return {
    canViewBilling: canViewBilling(user?.role),
    canPrintPackets: canPrintPackets(user?.role),
  };
}
