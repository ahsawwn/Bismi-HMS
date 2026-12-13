import { useState } from "react";
import { format, parseISO } from "date-fns";
import { CheckCircle2, CircleDot, Printer } from "lucide-react";
import { toast } from "sonner";

import { canAccess, LAB_ROLES } from "@/features/auth/lib/roles";
import { useRequestPrint } from "@/features/print-requests/hooks/usePrintRequests";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { ShareReferralButton } from "@/features/referrals/components/ShareReferralButton";
import { ResultEditor } from "./result-entry/ResultEditor";
import { useRecordLabResult, useSetLabOrderStatus } from "../hooks/useLabs";
import type { LabOrder } from "../schemas/labSchema";

export function LabOrderCard({ order }: { order: LabOrder }) {
  const [expanded, setExpanded] = useState(false);
  const setStatus = useSetLabOrderStatus();
  const record = useRecordLabResult();
  const sendReport = useRequestPrint();
  const { user } = useAuth();
  const canRefuse = canAccess(user?.role, LAB_ROLES);
  const canSendReport = canAccess(user?.role, ["lab", "admin"]);
  const canShareReferral = canAccess(user?.role, ["lab", "admin", "reception"]);

  function changeStatus(status: "in_progress" | "completed" | "cancelled") {
    setStatus.mutate(
      { id: order.id, input: { status } },
      {
        onSuccess: () => toast.success(`Order marked ${status.replace("_", " ")}`),
        onError: (error) => toast.error(error.message),
      }
    );
  }

  return (
    <div className="space-y-3 rounded-md border p-3">
      <div className="flex flex-wrap items-center gap-2">
        <Badge variant={order.status === "completed" ? "default" : "outline"}>
          {order.status.replace("_", " ")}
        </Badge>
        <span className="text-sm font-medium">
          {format(parseISO(order.orderedAt), "dd MMM yyyy, h:mm a")}
        </span>
        {order.isReferral && <Badge variant="secondary">Referral · IDC</Badge>}
        {order.isReferral && canShareReferral && <ShareReferralButton labOrderId={order.id} />}
        {order.completedAt && (
          <span className="text-xs text-muted-foreground">
            Completed {format(parseISO(order.completedAt), "dd MMM, h:mm a")}
          </span>
        )}
        <Button
          size="sm"
          variant="ghost"
          className="ml-auto"
          onClick={() => setExpanded((value) => !value)}
        >
          {expanded ? "Hide details" : "View details"}
        </Button>
      </div>
      {order.notes && <p className="text-sm text-muted-foreground">{order.notes}</p>}
      <div className="flex flex-wrap items-center gap-2 text-sm">
        <span className="text-muted-foreground">{order.items.length} test(s)</span>
        {canRefuse && order.status === "ordered" && (
          <Button size="sm" variant="outline" onClick={() => changeStatus("in_progress")}>
            <CircleDot /> Mark in progress
          </Button>
        )}
        {canRefuse && (order.status === "ordered" || order.status === "in_progress") && (
          <Button size="sm" variant="outline" onClick={() => changeStatus("completed")}>
            <CheckCircle2 /> Complete
          </Button>
        )}
        {canRefuse && (order.status === "ordered" || order.status === "in_progress") && (
          <Button size="sm" variant="ghost" onClick={() => changeStatus("cancelled")}>
            Cancel order
          </Button>
        )}
        {order.status === "completed" && canSendReport && (
          <Button
            size="sm"
            variant="outline"
            disabled={sendReport.isPending}
            onClick={() =>
              sendReport.mutate(
                { visitId: order.visitId, labOrderId: order.id, kind: "lab_report" },
                {
                  onSuccess: () => toast.success("Report sent to reception for printing"),
                  onError: (error) => toast.error(error.message),
                },
              )
            }
          >
            <Printer /> Send report to reception
          </Button>
        )}
      </div>
      {expanded && (
        <div className="space-y-3">
          {order.items.map((item) => (
            <ResultEditor
              key={item.id}
              item={item}
              visitId={order.visitId}
              record={record}
              locked={order.status === "cancelled" || !canRefuse}
              canRefuse={canRefuse}
            />
          ))}
        </div>
      )}
    </div>
  );
}
