import { useState } from "react";
import { format } from "date-fns";
import { Banknote, UsersRound } from "lucide-react";
import { Link } from "react-router-dom";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { useStaff } from "@/features/staff/hooks/useStaff";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { formatMoney, formatMonth } from "@/shared/lib/utils";
import { usePayroll } from "../hooks/usePayroll";
import { AddPaymentDialog } from "./AddPaymentDialog";
import { createPayrollColumns } from "./payroll-columns";

const MONTH_PATTERN = /^\d{4}-\d{2}$/;

export function PayrollTable() {
  const [month, setMonth] = useState(() => format(new Date(), "yyyy-MM"));
  const auth = useAuthStatus();
  const staff = useStaff();
  const payments = usePayroll(month);
  const canManage =
    auth.data?.currentUser?.role === "admin" ||
    auth.data?.currentUser?.role === "reception" ||
    auth.data?.currentUser?.role === "accountant";
  const activeStaff = (staff.data ?? []).filter((member) => member.active);
  const totalPaise = (payments.data ?? []).reduce((sum, payment) => sum + payment.amountPaise, 0);
  const columns = createPayrollColumns(canManage);

  if (staff.isError) {
    return <EmptyState icon={UsersRound} title="Could not load staff" description={staff.error.message} />;
  }

  if (!staff.isPending && activeStaff.length === 0) {
    return (
      <EmptyState
        icon={UsersRound}
        title="No staff to pay"
        description="Add a staff member under Settings before recording payroll."
        action={<Button asChild size="sm"><Link to="/settings/staff">Go to Staff</Link></Button>}
      />
    );
  }

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div className="space-y-1">
          <Label htmlFor="payroll-month">Payroll month</Label>
          <Input
            id="payroll-month"
            type="month"
            className="w-44"
            value={month}
            onChange={(event) => {
              if (MONTH_PATTERN.test(event.target.value)) setMonth(event.target.value);
            }}
          />
        </div>
        {canManage && <AddPaymentDialog month={month} />}
      </div>

      <Card>
        <CardContent className="flex items-center justify-between gap-4 pt-6">
          <div>
            <p className="text-sm text-muted-foreground">Paid in {formatMonth(month)}</p>
            <p className="text-2xl font-semibold tabular-nums">{formatMoney(totalPaise)}</p>
          </div>
          <Banknote className="size-8 text-muted-foreground" aria-hidden="true" />
        </CardContent>
      </Card>

      {payments.isError ? (
        <EmptyState icon={Banknote} title="Could not load payroll" description={payments.error.message} />
      ) : !payments.isPending && (payments.data ?? []).length === 0 ? (
        <EmptyState
          icon={Banknote}
          title="No payments this month"
          description={`No salary payments have been recorded for ${formatMonth(month)}.`}
        />
      ) : (
        <DataTable
          columns={columns}
          data={payments.data ?? []}
          isLoading={payments.isPending}
          searchKey="staffName"
          searchPlaceholder="Search payments…"
        />
      )}
    </div>
  );
}
