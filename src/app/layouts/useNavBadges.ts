import { useChatUnreadTotal } from "@/features/chat/hooks/useChat";
import { useUnreadOfKind } from "@/features/notifications/hooks/useNotificationCenter";
import { LAB_REPORT_READY } from "@/features/notifications/lib/notificationTarget";
import { usePharmacyLowStock } from "@/features/pharmacy/hooks/usePharmacy";
import type { NavItem } from "./sidebar-nav";

/** Counts shown beside navigation rows, keyed by route. */
export function useNavBadges(items: readonly NavItem[]): Record<string, number> {
  const shows = (path: string) => items.some((item) => item.to === path);
  const lowStock = usePharmacyLowStock(shows("/pharmacy"));
  const reports = useUnreadOfKind(LAB_REPORT_READY, shows("/print-inbox"));
  const chat = useChatUnreadTotal(shows("/chat"));
  return { "/pharmacy": lowStock.data ?? 0, "/print-inbox": reports, "/chat": chat };
}
