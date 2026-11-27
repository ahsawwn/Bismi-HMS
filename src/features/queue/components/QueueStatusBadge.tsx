import { StatusBadge, type StatusKind } from "@/shared/components/ui/status-badge";
import type { TokenStatus } from "../schemas/queueSchema";

const kinds: Record<TokenStatus, StatusKind> = {
  waiting: "pending",
  in_consult: "active",
  done: "finalized",
  skipped: "inactive",
  cancelled: "overdue",
};

const labels: Record<TokenStatus, string> = {
  waiting: "Waiting",
  in_consult: "In consult",
  done: "Done",
  skipped: "Skipped",
  cancelled: "Cancelled",
};

export function QueueStatusBadge({ status }: { status: TokenStatus }) {
  return <StatusBadge status={kinds[status]} label={labels[status]} />;
}
