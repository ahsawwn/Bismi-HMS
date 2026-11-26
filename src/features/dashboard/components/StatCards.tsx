import { Activity, Banknote, CircleDollarSign, Receipt, Stethoscope, UsersRound, Wallet } from "lucide-react";

import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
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
    <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
      {cards.map(({ label, value, hint, icon: Icon }) => (
        <Card key={label}>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">{label}</CardTitle>
            <Icon className="size-4 text-muted-foreground" aria-hidden="true" />
          </CardHeader>
          <CardContent>
            <p className="text-2xl font-semibold tabular-nums">{value}</p>
            <p className="text-xs text-muted-foreground">{hint}</p>
          </CardContent>
        </Card>
      ))}
      <Card className="sm:col-span-2 xl:col-span-3">
        <CardContent className="flex items-center gap-2 py-4 text-sm">
          <Activity className="size-4 text-muted-foreground" aria-hidden="true" />
          <span className="text-muted-foreground">Current shift</span>
          <span className="font-medium">
            {summary.activeShift
              ? `${summary.activeShift.shiftType} · ${summary.activeShift.businessDate}`
              : "No shift open"}
          </span>
        </CardContent>
      </Card>
    </div>
  );
}
