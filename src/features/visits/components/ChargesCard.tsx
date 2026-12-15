import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { formatMoney } from "@/shared/lib/utils";
import type { VisitDetail } from "../schemas/visitSchema";
import { AddChargeDialog } from "./AddChargeDialog";
import { ChargeRow } from "./ChargeRow";

/** The visit's bill. Balances can be collected after the bill itself is frozen. */
export function ChargesCard({ visit, readOnly }: { visit: VisitDetail; readOnly: boolean }) {
  const { canCollect } = usePermissions();
  const charges = visit.charges ?? [];
  const paid = charges.reduce((sum, charge) => sum + charge.paidPaise, 0);
  const balance = charges.reduce((sum, charge) => sum + charge.balancePaise, 0);
  const canPay = visit.status !== "cancelled";
  return (
    <Card>
      <CardHeader>
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <CardTitle>Charges</CardTitle>
            <p className="text-sm text-muted-foreground tabular">
              Total {formatMoney(visit.totalPaise ?? 0)} · Paid {formatMoney(paid)} · Balance{" "}
              {formatMoney(balance)}
            </p>
          </div>
          {/* add_visit_charge is desk-only (Capability::Desk); doctors have no path to
              it, so hide the trigger instead of letting it 403 on submit. */}
          {canCollect && !readOnly && <AddChargeDialog visitId={visit.id} />}
        </div>
      </CardHeader>
      <CardContent className="space-y-2">
        {readOnly && (
          <p className="rounded-md bg-muted p-3 text-xs text-muted-foreground">
            This visit is read-only because its shift is closed or the visit was cancelled.
            {canPay && balance > 0 && " An unpaid balance can still be collected."}
          </p>
        )}
        {charges.length === 0 && (
          <p className="py-6 text-center text-sm text-muted-foreground">No charges yet.</p>
        )}
        {charges.map((charge) => (
          <ChargeRow
            key={charge.id}
            charge={charge}
            canEdit={!readOnly && visit.status === "open"}
            canPay={canPay}
          />
        ))}
      </CardContent>
    </Card>
  );
}
