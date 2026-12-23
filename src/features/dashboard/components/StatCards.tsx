import { Activity, Banknote, CircleDollarSign, Receipt, Stethoscope, UsersRound, Wallet } from "lucide-react";

import { StatCard } from "@/shared/components/layout/StatCard";
import { formatMoney } from "@/shared/lib/utils";
import type { DashboardSummary } from "../schemas/dashboardSchema";

export function StatCards({ summary }: { summary: DashboardSummary }) {
  const cards = [
    {
      label: "Today's revenue",
      value: formatMoney(summary.today.revenuePaise),
      hint: `${summary.today.cashPaise === summary.today.revenuePaise ? "All" : "Partly"} collected in cash`,
      icon: CircleDollarSign,
    },
    {
      label: "Other income",
      value: formatMoney(summary.today.miscIncomePaise),
      hint: "Donations, canteen and similar receipts",
      icon: Wallet,
    },
    {
      label: "Today's expenses",
      value: formatMoney(summary.today.expensesPaise),
      hint: "Recorded against today",
      icon: Receipt,
    },
    {
      label: "Payroll today",
      value: formatMoney(summary.today.payrollPaise),
      hint: "Salary payments made today",
      icon: UsersRound,
    },
    {
      label: "Net today",
      value: formatMoney(summary.today.netPaise),
      hint: "Income minus expenses and payroll",
      icon: Banknote,
    },
    {
      label: "Visits today",
      value: String(summary.today.visits),
      hint: `${summary.today.completedVisits} completed`,
      icon: Stethoscope,
    },
  ];

  return (
    <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
      {cards.map((card) => <StatCard key={card.label} {...card} />)}
      <StatCard
        icon={Activity}
        label="Current shift"
        value={summary.activeShift?.shiftType ?? "No shift open"}
        valueClassName="capitalize"
        hint={summary.activeShift?.businessDate}
      />
    </div>
  );
}
