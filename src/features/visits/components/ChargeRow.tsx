import { useState } from "react";
import { Ban, ChevronDown, ChevronRight, Plus } from "lucide-react";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { ChargeBalance } from "@/features/payments/components/ChargeBalance";
import { PaymentHistory } from "@/features/payments/components/PaymentHistory";
import { VoidChargeDialog } from "@/features/payments/components/VoidChargeDialog";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import type { VisitCharge } from "../schemas/visitSchema";
import { CollectPaymentDialog } from "./CollectPaymentDialog";
import { DeleteChargeButton } from "./DeleteChargeButton";
import { RequirePermission } from "@/features/permissions/components/RequirePermission";

/** One charge: what is paid, what is owed, and its payment history. */
export function ChargeRow({
  charge, canEdit, canPay,
}: {
  charge: VisitCharge;
  /** The bill is still open: charges may be voided or deleted. */
  canEdit: boolean;
  /** Money can still be taken, also after invoicing. */
  canPay: boolean;
}) {
  const { canCollect, canDelete } = usePermissions();
  const [expanded, setExpanded] = useState(false);
  const [dialog, setDialog] = useState<"collect" | "void" | null>(null);
  const close = () => setDialog(null);

  return (
    <div className="rounded-md border text-sm">
      <div className="flex flex-wrap items-center gap-3 p-3">
        <Button
          variant="ghost"
          size="icon-sm"
          aria-expanded={expanded}
          aria-label={`Payment history of ${charge.description}`}
          onClick={() => setExpanded(!expanded)}
        >
          {expanded ? <ChevronDown /> : <ChevronRight />}
        </Button>
        <Badge variant="outline" className="capitalize">{charge.category.replace("_", " ")}</Badge>
        <span className="font-medium">{charge.description}</span>
        <span className="ml-auto"><ChargeBalance charge={charge} /></span>
        <div className="ml-auto flex items-center gap-1 sm:ml-0">
          {canCollect && canPay && charge.balancePaise > 0 && (
            <Button size="sm" variant="outline" onClick={() => setDialog("collect")}>
              {charge.paidPaise > 0 ? <><Plus /> Add Payment</> : "Collect Payment"}
            </Button>
          )}
          {canCollect && canEdit && (
            <RequirePermission permission="void_charge" action="void a charge">
              <Button
                size="icon-sm"
                variant="ghost"
                title="Void charge"
                aria-label={`Void ${charge.description}`}
                onClick={() => setDialog("void")}
              >
                <Ban />
              </Button>
            </RequirePermission>
          )}
          {canDelete && canEdit && <DeleteChargeButton charge={charge} />}
        </div>
      </div>
      {expanded && (
        <div className="border-t bg-muted/30 p-3">
          <PaymentHistory chargeId={charge.id} />
        </div>
      )}
      {dialog === "collect" && <CollectPaymentDialog charge={charge} onClose={close} />}
      {dialog === "void" && <VoidChargeDialog charge={charge} onClose={close} />}
    </div>
  );
}
