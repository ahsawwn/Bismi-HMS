import { CheckCircle2, Receipt, Stethoscope, Wallet } from "lucide-react";

import { StatCard } from "@/shared/components/layout/StatCard";
import { formatMoney } from "@/shared/lib/utils";
import type { PatientHistory } from "../../schemas/patientHistorySchema";

/** Visits and, for roles that may see it, the money. */
export function PatientStats({ history }: { history: PatientHistory }) {
  const visits = history.visits.filter((visit) => visit.status !== "cancelled").length;
  const { money } = history;
  return (
    <div className="stat-grid sm:grid-cols-2 xl:grid-cols-4">
      <StatCard icon={Stethoscope} label="Total visits" value={String(visits)} />
      {money && (
        <>
          <StatCard icon={Receipt} label="Total billed" value={formatMoney(money.billedPaise)} />
          <StatCard icon={CheckCircle2} label="Total paid" value={formatMoney(money.paidPaise)} />
          {money.outstandingPaise > 0 && (
            <StatCard icon={Wallet} label="Outstanding balance" value={formatMoney(money.outstandingPaise)} valueClassName="text-destructive" />
          )}
        </>
      )}
    </div>
  );
}
