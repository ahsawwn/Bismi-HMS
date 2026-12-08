import { useCallback } from "react";
import { useSearchParams } from "react-router-dom";

import { BulkCollectDialog } from "@/features/patient-billing/components/BulkCollectDialog";
import { useVisit } from "@/features/visits/hooks/useVisits";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { OrderVisitSection } from "./components/order-page/OrderVisitSection";
import { useOrderLabTests } from "./components/order-page/useOrderLabTests";
import { LabTestBrowser } from "./components/test-browser/LabTestBrowser";
import { OrderSummaryPanel } from "./components/test-browser/OrderSummaryPanel";
import { SelectionChips } from "./components/test-browser/SelectionChips";

/** Reception's lab ordering: patient, scrollable grouped tests, summary, pay now or later. */
export default function OrderLabTestsPage() {
  const [params, setParams] = useSearchParams();
  const visitId = Number(params.get("visitId")) || null;
  const visit = useVisit(visitId ?? 0);
  const setVisit = useCallback(
    (id: number | null) => setParams(id ? { visitId: String(id) } : {}, { replace: true }),
    [setParams],
  );
  const order = useOrderLabTests(visitId, visit.data?.patientId ?? null, setVisit);
  const ready = visit.data?.status === "open" && order.selection.count > 0;
  const busy = order.create.isPending;

  return (
    <PageContainer max="wide">
      <PageHeader title="Order lab tests" description="Pick the patient, add tests from the slip, then collect payment or bill later." />
      <div className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_20rem]">
        <div className="min-w-0 space-y-4">
          <OrderVisitSection
            visitId={visitId}
            onVisit={setVisit}
            onCreateWalkIn={(id) => order.walkIn.mutate(id)}
            creating={order.walkIn.isPending}
          />
          <section className="space-y-3 rounded-xl border bg-card p-4 shadow-sm">
            <LabTestBrowser
              tests={order.tests.data}
              profiles={order.profiles.data}
              loading={order.tests.isPending || order.profiles.isPending}
              selection={order.selection}
              showPrices
            />
          </section>
          <section className="space-y-2 rounded-xl border bg-card p-4 shadow-sm">
            <h2 className="text-sm font-semibold">Added</h2>
            <SelectionChips
              tests={order.tests.data}
              profiles={order.profiles.data}
              selection={order.selection}
              showPrices
            />
          </section>
        </div>
        <aside className="space-y-3 lg:sticky lg:top-4 lg:self-start">
          <OrderSummaryPanel selection={order.selection} showPrices>
            <FormErrorBanner mutation={order.create} />
            <div className="grid gap-1.5">
              <Label htmlFor="order-notes">Notes</Label>
              <Textarea id="order-notes" value={order.notes} onChange={(e) => order.setNotes(e.target.value)} />
            </div>
            <Button className="w-full" disabled={!ready || busy} onClick={() => order.submit(true)}>
              {busy ? "Saving…" : "Order and collect payment"}
            </Button>
            <Button className="w-full" variant="outline" disabled={!ready || busy} onClick={() => order.submit(false)}>
              Order and pay later
            </Button>
            {!visitId && <p className="text-xs text-muted-foreground">Pick a patient with an open visit first.</p>}
          </OrderSummaryPanel>
        </aside>
      </div>
      {order.collect && (
        <BulkCollectDialog
          patientId={order.collect.patientId}
          charges={order.collect.charges}
          onClose={order.closeCollect}
        />
      )}
    </PageContainer>
  );
}
