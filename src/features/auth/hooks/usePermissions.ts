import {
  canCollect,
  canDelete,
  canManageIpd,
  canPrintPackets,
  canViewBilling,
} from "../lib/permissions";
import { useAuth } from "../providers/AuthProvider";

export function usePermissions() {
  const { user } = useAuth();
  return {
    canViewBilling: canViewBilling(user),
    canCollect: canCollect(user),
    canPrintPackets: canPrintPackets(user),
    canManageIpd: canManageIpd(user),
    canDelete: canDelete(user),
  };
}
