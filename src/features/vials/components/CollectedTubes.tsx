import { useState } from "react";
import { toast } from "sonner";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import type { VisitVial } from "../api/vialApi";
import { useRejectVial } from "../hooks/useVials";
import { CapDot } from "./CapDot";

const STATUS = {
  collected: "Collected",
  dispatched_external: "Sent out",
  received_lab: "At lab",
  rejected: "Rejected",
} as const;

/** Tubes already drawn. The lab may reject one (haemolysed, clotted…) with a reason. */
export function CollectedTubes({ vials, canReject }: { vials: VisitVial[]; canReject: boolean }) {
  const reject = useRejectVial();
  const [rejecting, setRejecting] = useState<number | null>(null);
  const [reason, setReason] = useState("");
  if (vials.length === 0) return null;

  function confirm(id: number) {
    reject.mutate(
      { id, reason },
      {
        onSuccess: () => {
          toast.success("Tube rejected; draw it again");
          setRejecting(null);
          setReason("");
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  return (
    <div className="space-y-2">
      <h4 className="text-sm font-medium">Collected</h4>
      {vials.map((vial) => (
        <div key={vial.id} className="space-y-2 rounded-md border px-3 py-2 text-sm">
          <div className="flex flex-wrap items-center gap-2">
            <CapDot color={vial.capColor} />
            <span className="font-mono">{vial.barcode}</span>
            <span className="text-muted-foreground">{vial.vialTypeName}</span>
            <Badge variant={vial.status === "rejected" ? "destructive" : "outline"}>{STATUS[vial.status]}</Badge>
            {canReject && vial.status === "collected" && rejecting !== vial.id && (
              <Button type="button" size="sm" variant="ghost" className="ml-auto" onClick={() => setRejecting(vial.id)}>
                Reject
              </Button>
            )}
          </div>
          {vial.rejectionReason && <p className="text-xs text-muted-foreground">{vial.rejectionReason}</p>}
          {rejecting === vial.id && (
            <div className="flex gap-2">
              <Input autoFocus placeholder="Reason, e.g. Haemolysed" value={reason}
                onChange={(event) => setReason(event.target.value)} />
              <Button type="button" size="sm" variant="destructive" disabled={!reason.trim()}
                loading={reject.isPending} onClick={() => confirm(vial.id)}>
                Reject
              </Button>
              <Button type="button" size="sm" variant="outline" onClick={() => setRejecting(null)}>
                Cancel
              </Button>
            </div>
          )}
        </div>
      ))}
    </div>
  );
}
