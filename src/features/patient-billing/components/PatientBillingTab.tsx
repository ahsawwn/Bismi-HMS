import { useState } from "react";
import { HandCoins, MessageSquare, Receipt } from "lucide-react";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { VoidChargeDialog } from "@/features/payments/components/VoidChargeDialog";
import { CollectPaymentDialog } from "@/features/visits/components/CollectPaymentDialog";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { formatMoney } from "@/shared/lib/utils";
import { useBillingSummary, usePatientCharges } from "../hooks/usePatientBilling";
import { defaultFilter, isCollectable } from "../lib/billing";
import type { BillingCharge } from "../schemas/patientBillingSchema";
import { useOutstandingCharges } from "../hooks/useOutstandingCharges";
import { BillingFilters } from "./BillingFilters";
import { BillingSummaryCards } from "./BillingSummaryCards";
import { BulkCollectDialog } from "./BulkCollectDialog";
import { ChargesTable } from "./ChargesTable";
import { PaymentsTimeline } from "./PaymentsTimeline";
import { StatementButton } from "./StatementButton";

/** /patients/:id/billing: what the patient owes, what they paid, and collection. */
export function PatientBillingTab({ patientId }: { patientId: number }) {
  const { canCollect } = usePermissions();
  const [filter, setFilter] = useState(defaultFilter);
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [single, setSingle] = useState<BillingCharge | null>(null);
  const [bulk, setBulk] = useState<BillingCharge[] | null>(null);
  const [voiding, setVoiding] = useState<BillingCharge | null>(null);
  const summary = useBillingSummary(patientId);
  const charges = usePatientCharges(patientId, filter);
  const outstanding = useOutstandingCharges(patientId, canCollect);

  const rows = charges.data ?? [];
  const picked = rows.filter((charge) => selected.has(charge.id) && isCollectable(charge));
  const pickedTotal = picked.reduce((sum, charge) => sum + charge.balancePaise, 0);

  function select(ids: number[], checked: boolean) {
    setSelected((current) => {
      const next = new Set(current);
      for (const id of ids) {
        if (checked) next.add(id);
        else next.delete(id);
      }
      return next;
    });
  }

  function collect(list: BillingCharge[]) {
    if (list.length === 1) setSingle(list[0]);
    else if (list.length > 1) setBulk(list);
  }

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-end gap-2">
        <StatementButton patientId={patientId} from={filter.from} to={filter.to} />
      </div>
      <BillingSummaryCards
        summary={summary.data}
        onPayAll={canCollect ? () => collect(outstanding()) : undefined}
      />
      {summary.isError && <p className="text-sm text-destructive">{summary.error.message}</p>}
      <BillingFilters filter={filter} onChange={(next) => { setFilter(next); setSelected(new Set()); }} />
      {picked.length > 0 && (
        <div className="flex flex-wrap items-center gap-2 rounded-md border bg-muted/50 p-2 text-sm">
          <span className="px-2 font-medium">
            {picked.length} selected · <span className="tabular">{formatMoney(pickedTotal)}</span>
          </span>
          <Button size="sm" onClick={() => collect(picked)}>
            <HandCoins /> Collect selected
          </Button>
          <StatementButton patientId={patientId} from={filter.from} to={filter.to} />
          <Button size="sm" variant="outline" disabled title="SMS reminders are not set up yet">
            <MessageSquare /> Send reminder
          </Button>
          <Button size="sm" variant="ghost" onClick={() => setSelected(new Set())}>Clear</Button>
        </div>
      )}
      {charges.isPending ? (
        <Skeleton className="h-48 w-full" />
      ) : charges.isError ? (
        <EmptyState icon={Receipt} title="Could not load charges" description={charges.error.message} />
      ) : rows.length === 0 ? (
        <EmptyState icon={Receipt} title="No charges" description="Nothing matches these filters." />
      ) : (
        <ChargesTable
          charges={rows}
          selected={selected}
          onSelect={select}
          actions={{ canCollect, onCollect: (charge) => setSingle(charge), onVoid: setVoiding }}
        />
      )}
      <PaymentsTimeline patientId={patientId} />
      {single && <CollectPaymentDialog charge={single} onClose={() => { setSingle(null); setSelected(new Set()); }} />}
      {bulk && (
        <BulkCollectDialog
          patientId={patientId}
          charges={bulk}
          onClose={() => { setBulk(null); setSelected(new Set()); }}
        />
      )}
      {voiding && <VoidChargeDialog charge={voiding} onClose={() => setVoiding(null)} />}
    </div>
  );
}
