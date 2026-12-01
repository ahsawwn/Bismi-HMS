import { useState } from "react";
import type { ColumnDef } from "@tanstack/react-table";
import { HandCoins } from "lucide-react";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { ChargeStatusBadge } from "@/features/payments/components/ChargeBalance";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { Button } from "@/shared/components/ui/button";
import { rupeesFromPaise } from "@/shared/components/ui/money-input";
import { formatMoney } from "@/shared/lib/utils";
import type { PatientHistory, PatientVisit } from "../../schemas/patientHistorySchema";
import { CollectOutstandingDialog } from "./CollectOutstandingDialog";
import { dateColumn, moneyColumn, textColumn } from "./columns";
import { VisitBill } from "./VisitBill";

/** Same names as a charge's state, worked out for the whole bill. */
function billStatus(visit: PatientVisit): "unpaid" | "partial" | "paid" | "voided" {
  if (visit.status === "cancelled") return "voided";
  if ((visit.balancePaise ?? 0) <= 0) return "paid";
  return (visit.paidPaise ?? 0) > 0 ? "partial" : "unpaid";
}

const status: ColumnDef<PatientVisit> = {
  ...textColumn<PatientVisit>("status", "Status", billStatus),
  cell: ({ row }) => <ChargeStatusBadge status={billStatus(row.original)} />,
};

const columns: ColumnDef<PatientVisit>[] = [
  textColumn("invoice", "Invoice", (visit) => visit.invoiceNumber ?? `Visit #${visit.id} (not issued)`, "font-medium"),
  dateColumn("businessDate", "Date", (visit) => visit.businessDate),
  textColumn("doctor", "Doctor", (visit) => visit.doctorName),
  moneyColumn("total", "Total", (visit) => visit.totalPaise),
  moneyColumn("paid", "Paid", (visit) => visit.paidPaise),
  moneyColumn("balance", "Balance", (visit) => visit.balancePaise),
  status,
];

/** Every bill, with each charge's payments under its row. */
export function BillingTab({ history, fileName }: { history: PatientHistory; fileName: string }) {
  const { canCollect } = usePermissions();
  const [collecting, setCollecting] = useState(false);
  const outstanding = history.money?.outstandingPaise ?? 0;
  const bills = history.visits.filter(
    (visit) => visit.invoiceNumber || (visit.totalPaise ?? 0) > 0 || (visit.paidPaise ?? 0) !== 0,
  );
  return (
    <div className="space-y-2">
      {outstanding > 0 && canCollect && (
        <Button size="sm" onClick={() => setCollecting(true)}>
          <HandCoins /> Collect outstanding {formatMoney(outstanding)}
        </Button>
      )}
      <DataTable
        columns={columns}
        data={bills}
        searchPlaceholder="Search invoices…"
        renderExpanded={(visit) => <VisitBill visitId={visit.id} />}
        csv={{
          filename: `${fileName}-invoices.csv`,
          header: ["Invoice", "Date", "Doctor", "Total (PKR)", "Paid (PKR)", "Balance (PKR)", "Status"],
          row: (visit) => [
            visit.invoiceNumber ?? "",
            visit.businessDate,
            visit.doctorName ?? "",
            rupeesFromPaise(visit.totalPaise ?? 0),
            rupeesFromPaise(visit.paidPaise ?? 0),
            rupeesFromPaise(visit.balancePaise ?? 0),
            billStatus(visit),
          ],
        }}
      />
      {collecting && (
        <CollectOutstandingDialog
          charges={history.outstanding ?? []}
          onClose={() => setCollecting(false)}
        />
      )}
    </div>
  );
}
