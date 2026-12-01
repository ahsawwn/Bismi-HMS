import { cn, formatMoney } from "@/shared/lib/utils";
import type { PatientHistory } from "../../schemas/patientHistorySchema";

/** Visits and, for roles that may see it, the money. */
export function PatientStats({ history }: { history: PatientHistory }) {
  const visits = history.visits.filter((visit) => visit.status !== "cancelled").length;
  const { money } = history;
  return (
    <dl className="grid grid-cols-2 gap-3 sm:grid-cols-4">
      <Stat label="Total Visits" value={String(visits)} />
      {money && (
        <>
          <Stat label="Total Billed" value={formatMoney(money.billedPaise)} />
          <Stat label="Total Paid" value={formatMoney(money.paidPaise)} />
          {money.outstandingPaise > 0 && (
            <Stat label="Outstanding Balance" value={formatMoney(money.outstandingPaise)} danger />
          )}
        </>
      )}
    </dl>
  );
}

function Stat({ label, value, danger = false }: { label: string; value: string; danger?: boolean }) {
  return (
    <div className="rounded-lg border bg-card px-4 py-3">
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className={cn("tabular text-lg font-semibold", danger && "text-destructive")}>{value}</dd>
    </div>
  );
}
