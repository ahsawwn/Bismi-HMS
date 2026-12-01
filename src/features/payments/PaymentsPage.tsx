import { useState } from "react";
import { subDays } from "date-fns";
import { Download, Wallet } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { DatePicker, toIsoDate } from "@/shared/components/ui/date-picker";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { downloadCsv } from "@/shared/lib/csv";
import { formatMoney } from "@/shared/lib/utils";
import { MethodSelect } from "./components/MethodSelect";
import { paymentColumns } from "./components/payment-columns";
import { ReversePaymentDialog } from "./components/ReversePaymentDialog";
import { useDebounced } from "./hooks/useDebounced";
import { usePayments } from "./hooks/usePayments";
import { paymentsCsv } from "./lib/csv";
import { paymentMethodSchema } from "./lib/methods";
import type { PaymentRow } from "./schemas/paymentSchema";

const ALL = { value: "all", label: "All methods" };

/** Every payment and reversal by business date, for reconciling and refunds. */
export default function PaymentsPage() {
  const { canCollect } = usePermissions();
  const [from, setFrom] = useState(() => toIsoDate(subDays(new Date(), 7)));
  const [to, setTo] = useState(() => toIsoDate(new Date()));
  const [method, setMethod] = useState(ALL.value);
  const [patient, setPatient] = useState("");
  const [reversing, setReversing] = useState<PaymentRow | null>(null);
  const payments = usePayments({
    from,
    to,
    method: method === ALL.value ? null : paymentMethodSchema.parse(method),
    patient: useDebounced(patient.trim(), 300) || null,
  });
  const rows = payments.data ?? [];
  const total = rows.reduce((sum, row) => sum + row.amountPaise, 0);

  function exportCsv() {
    downloadCsv(`payments-${from}-to-${to}.csv`, paymentsCsv(rows));
    toast.success(`Exported ${rows.length} payment${rows.length === 1 ? "" : "s"}`);
  }

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Payments"
        description="Money received from patients. Corrections are reversals; nothing is deleted."
        action={
          <Button variant="outline" onClick={exportCsv} disabled={rows.length === 0}>
            <Download /> Export CSV
          </Button>
        }
      />
      <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
        <div className="grid gap-1.5">
          <Label htmlFor="payments-from">From</Label>
          <DatePicker id="payments-from" value={from} onChange={(value) => value && setFrom(value)} />
        </div>
        <div className="grid gap-1.5">
          <Label htmlFor="payments-to">To</Label>
          <DatePicker id="payments-to" value={to} onChange={(value) => value && setTo(value)} />
        </div>
        <div className="grid gap-1.5">
          <Label htmlFor="payments-method">Method</Label>
          <MethodSelect id="payments-method" value={method} onChange={setMethod} extra={ALL} />
        </div>
        <div className="grid gap-1.5">
          <Label htmlFor="payments-patient">Patient</Label>
          <Input
            id="payments-patient"
            value={patient}
            maxLength={100}
            placeholder="Search by name"
            onChange={(event) => setPatient(event.target.value)}
          />
        </div>
      </div>
      {from > to && <p className="text-sm text-destructive">From must not be later than To.</p>}
      {payments.isError && <p className="text-sm text-destructive">{payments.error.message}</p>}
      {payments.isSuccess && rows.length === 0 ? (
        <EmptyState
          icon={Wallet}
          title="No payments found"
          description="Change the dates or filters, or collect a payment on a visit."
        />
      ) : (
        <>
          <p className="text-sm text-muted-foreground">
            Net received <span className="font-medium text-foreground tabular">{formatMoney(total)}</span>
          </p>
          <DataTable
            columns={paymentColumns(canCollect ? setReversing : undefined)}
            data={rows}
            isLoading={payments.isPending}
          />
        </>
      )}
      {reversing && (
        <ReversePaymentDialog payment={reversing} onClose={() => setReversing(null)} />
      )}
    </PageContainer>
  );
}
