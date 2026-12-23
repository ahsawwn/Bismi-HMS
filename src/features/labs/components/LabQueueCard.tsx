import { format, parseISO } from "date-fns";
import { FlaskConical } from "lucide-react";

import { ShareReferralButton } from "@/features/referrals/components/ShareReferralButton";
import { Badge } from "@/shared/components/ui/badge";
import { PatientCnic } from "@/shared/components/ui/copy-text";
import { RowContextMenu } from "@/shared/components/ui/row-context-menu";
import type { LabOrderSummary } from "../schemas/labSchema";

interface LabQueueCardProps {
  order: LabOrderSummary;
  /** Lab and desk roles may open the referral WhatsApp link. */
  canShare: boolean;
  onOpen: () => void;
}

/** One lab order on the queue board. Click or right-click to open it. */
export function LabQueueCard({ order, canShare, onOpen }: LabQueueCardProps) {
  return (
    <RowContextMenu
      label="Order actions"
      actions={[{ label: "Open order", icon: <FlaskConical />, onSelect: onOpen }]}
    >
      <div className="relative space-y-2 rounded-lg border bg-card p-4 transition-colors hover:bg-accent/50">
        <div className="flex items-start justify-between gap-2">
          <button
            type="button"
            onClick={onOpen}
            className="min-w-0 truncate text-left font-medium outline-none after:absolute after:inset-0 after:rounded-lg focus-visible:after:ring-2 focus-visible:after:ring-ring"
          >
            {order.patientName ?? "Unknown patient"}
          </button>
          <span className="tabular shrink-0 text-xs text-muted-foreground">#{order.id}</span>
        </div>
        <div className="relative z-10 w-fit"><PatientCnic cnic={order.patientCnic} /></div>
        <p className="text-xs text-muted-foreground">
          {order.testCount} {order.testCount === 1 ? "test" : "tests"} · {format(parseISO(order.orderedAt), "dd MMM, h:mm a")}
        </p>
        {order.isReferral && (
          <div className="relative z-10 flex w-fit items-center gap-2">
            <Badge variant="secondary">IDC</Badge>
            {canShare && <ShareReferralButton labOrderId={order.id} />}
          </div>
        )}
      </div>
    </RowContextMenu>
  );
}
