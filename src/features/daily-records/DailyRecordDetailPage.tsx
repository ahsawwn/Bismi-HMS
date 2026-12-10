import { useCallback, useEffect, useState } from "react";
import { Link, useNavigate, useParams } from "react-router-dom";
import { format, parseISO } from "date-fns";
import { AlertTriangle, ArrowLeft, LockKeyhole, RotateCcw } from "lucide-react";
import { toast } from "sonner";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { MethodTotalsList } from "@/features/payments/components/MethodTotalsList";
import {
  Alert, AlertDescription, AlertTitle,
} from "@/shared/components/ui/alert";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import {
  Table, TableBody, TableCell, TableHead, TableHeader, TableRow,
} from "@/shared/components/ui/table";
import { formatMoney } from "@/shared/lib/utils";
import {
  useDailyRecord, useFinalizeDailyRecord, useReopenDailyRecord, useUpdateDailyRecordNotes,
} from "./hooks/useDailyRecords";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { RequirePermission } from "@/features/permissions/components/RequirePermission";
import { DayEarningsStrip } from "@/features/earnings/components/DayEarningsStrip";

function TotalCard({ label, value, hint }: { label: string; value: string; hint?: string }) {
  return (
    <Card>
      <CardHeader className="pb-2">
        <CardTitle className="text-sm font-medium text-muted-foreground">{label}</CardTitle>
      </CardHeader>
      <CardContent>
        <p className="text-xl font-semibold tabular-nums">{value}</p>
        {hint && <p className="mt-1 text-xs text-muted-foreground">{hint}</p>}
      </CardContent>
    </Card>
  );
}

export default function DailyRecordDetailPage() {
  const { date = "" } = useParams();
  const navigate = useNavigate();
  const auth = useAuthStatus();
  const day = useDailyRecord(date);
  const finalize = useFinalizeDailyRecord();
  const reopen = useReopenDailyRecord();
  const saveNotes = useUpdateDailyRecordNotes();
  const [finalizedBy, setFinalizedBy] = useState("");
  const [notes, setNotes] = useState("");
  const [reason, setReason] = useState("");

  const detail = day.data;
  const finalized = detail?.record.status === "finalized";
  const canFinalize = auth.data?.currentUser?.role === "admin";

  useEffect(() => {
    if (!detail) return;
    setFinalizedBy(detail.suggestedFinalizedBy ?? "");
    setNotes(detail.record.notes ?? "");
  }, [detail?.record.id, detail?.record.status, detail?.suggestedFinalizedBy, detail?.record.notes]);

  const handleFinalize = useCallback(() => {
    if (!canFinalize || finalized || finalize.isPending) return;
    finalize.mutate(
      { date, input: { finalizedBy: finalizedBy.trim(), notes: notes.trim() || null } },
      {
        onSuccess: () => toast.success("Day finalized"),
        onError: (error) => toast.error(error.message),
      }
    );
  }, [canFinalize, finalized, finalize, date, finalizedBy, notes]);

  useEffect(() => {
    if (!canFinalize || finalized) return;
    function onKeyDown(event: KeyboardEvent) {
      if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
        event.preventDefault();
        handleFinalize();
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [canFinalize, finalized, handleFinalize]);

  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) {
    return <p className="text-sm text-destructive">Invalid business date.</p>;
  }
  if (day.isPending) {
    return <div className="space-y-4"><Skeleton className="h-8 w-64" /><Skeleton className="h-48 w-full" /></div>;
  }
  if (day.isError || !detail) {
    return <p className="text-sm text-destructive">{day.error?.message ?? "Day Book not found"}</p>;
  }

  const { record } = detail;
  const dateLabel = format(parseISO(record.businessDate), "EEEE, dd MMM yyyy");

  return (
    <PageContainer max="wide">
      <Button variant="ghost" size="sm" onClick={() => navigate("/daily-records")}>
        <ArrowLeft /> Back to daily records
      </Button>

      <header className="flex flex-wrap items-start justify-between gap-4 border-b pb-5">
        <div className="space-y-1">
          <div className="flex items-center gap-3">
            <h1 className="text-2xl font-semibold tracking-tight">{dateLabel}</h1>
            <StatusBadge status={record.status} />
          </div>
          <p className="text-sm text-muted-foreground">
            Day Book for {record.businessDate}. Opening + income − expenses − payroll = closing.
          </p>
        </div>
      </header>

      {finalized && (
        <Alert className="border-emerald-300 bg-emerald-50 text-emerald-950 dark:border-emerald-900 dark:bg-emerald-950 dark:text-emerald-100">
          <LockKeyhole className="size-4" aria-hidden="true" />
          <AlertTitle>Finalized and read-only</AlertTitle>
          <AlertDescription>
            Finalized by {record.finalizedBy ?? "unknown"}
            {record.finalizedAt ? ` at ${record.finalizedAt.replace("T", " ")}` : ""}. Reopen with a
            reason to correct entries, then finalize again.
          </AlertDescription>
        </Alert>
      )}

      {!finalized && detail.openShiftIds.length > 0 && (
        <Alert variant="warning">
          <AlertTriangle className="size-4" aria-hidden="true" />
          <AlertTitle>Shifts still open</AlertTitle>
          <AlertDescription>
            Close shift {detail.openShiftIds.join(", ")} before finalizing this day.
          </AlertDescription>
        </Alert>
      )}

      {!finalized && record.reopenedReason && (
        <Alert variant="warning">
          <RotateCcw className="size-4" aria-hidden="true" />
          <AlertTitle>Reopened</AlertTitle>
          <AlertDescription>Reason: {record.reopenedReason}</AlertDescription>
        </Alert>
      )}

      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <TotalCard label="Opening balance" value={formatMoney(record.openingBalancePaise)} />
        <TotalCard label="Patient payments" value={formatMoney(detail.chargeIncomePaise)} hint="Received by this day's shifts, less reversals" />
        <TotalCard label="Other income" value={formatMoney(detail.miscIncomePaise)} hint="Donations, canteen and similar receipts" />
        <TotalCard label="Expenses" value={formatMoney(record.totalExpensePaise)} />
        <TotalCard label="Payroll" value={formatMoney(record.totalPayrollPaise)} />
        <TotalCard label="Closing balance" value={formatMoney(record.closingBalancePaise)} />
      </div>

      <div className="grid gap-6 lg:grid-cols-2">
        <Card>
          <CardHeader><CardTitle>Receipts by method</CardTitle></CardHeader>
          <CardContent><MethodTotalsList totals={detail.receiptsByMethod} /></CardContent>
        </Card>

        <Card>
          <CardHeader><CardTitle>Shifts</CardTitle></CardHeader>
          <CardContent className="p-0">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Shift</TableHead>
                  <TableHead>Opened by</TableHead>
                  <TableHead className="text-right">Opening cash</TableHead>
                  <TableHead>Status</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {detail.shifts.length === 0 ? (
                  <TableRow><TableCell colSpan={4} className="text-center text-muted-foreground">No shifts for this date.</TableCell></TableRow>
                ) : detail.shifts.map((shift) => (
                  <TableRow key={shift.id}>
                    <TableCell className="capitalize">{shift.shiftType}</TableCell>
                    <TableCell>{shift.openedBy ?? "—"}</TableCell>
                    <TableCell className="text-right tabular-nums">{formatMoney(shift.openingCashPaise)}</TableCell>
                    <TableCell><StatusBadge status={shift.closed ? "finalized" : "pending"} label={shift.closed ? "Closed" : "Open"} /></TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </CardContent>
        </Card>

        <Card>
          <CardHeader><CardTitle>Other income</CardTitle></CardHeader>
          <CardContent className="p-0">
            <Table>
              <TableHeader>
                <TableRow><TableHead>Source</TableHead><TableHead>Description</TableHead><TableHead className="text-right">Amount</TableHead></TableRow>
              </TableHeader>
              <TableBody>
                {detail.miscIncome.length === 0 ? (
                  <TableRow><TableCell colSpan={3} className="text-center text-muted-foreground">No misc income recorded.</TableCell></TableRow>
                ) : detail.miscIncome.map((income) => (
                  <TableRow key={income.id}>
                    <TableCell className="capitalize">{income.source}</TableCell>
                    <TableCell>{income.description}</TableCell>
                    <TableCell className="text-right tabular-nums">{formatMoney(income.amountPaise)}</TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </CardContent>
        </Card>

        <Card>
          <CardHeader><CardTitle>Expenses</CardTitle></CardHeader>
          <CardContent className="p-0">
            <Table>
              <TableHeader>
                <TableRow><TableHead>Category</TableHead><TableHead>Description</TableHead><TableHead className="text-right">Amount</TableHead></TableRow>
              </TableHeader>
              <TableBody>
                {detail.expenses.length === 0 ? (
                  <TableRow><TableCell colSpan={3} className="text-center text-muted-foreground">No expenses recorded.</TableCell></TableRow>
                ) : detail.expenses.map((expense) => (
                  <TableRow key={expense.id}>
                    <TableCell className="capitalize">{expense.category}</TableCell>
                    <TableCell>{expense.description}</TableCell>
                    <TableCell className="text-right tabular-nums">{formatMoney(expense.amountPaise)}</TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </CardContent>
        </Card>

        <Card>
          <CardHeader><CardTitle>Payroll</CardTitle></CardHeader>
          <CardContent className="p-0">
            <Table>
              <TableHeader>
                <TableRow><TableHead>Staff</TableHead><TableHead>Method</TableHead><TableHead className="text-right">Amount</TableHead></TableRow>
              </TableHeader>
              <TableBody>
                {detail.payroll.length === 0 ? (
                  <TableRow><TableCell colSpan={3} className="text-center text-muted-foreground">No payroll paid on this date.</TableCell></TableRow>
                ) : detail.payroll.map((payment) => (
                  <TableRow key={payment.id}>
                    <TableCell>{payment.staffName}</TableCell>
                    <TableCell className="capitalize">{payment.paymentMethod}</TableCell>
                    <TableCell className="text-right tabular-nums">{formatMoney(payment.amountPaise)}</TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </CardContent>
        </Card>
      </div>

      <Card>
        <CardHeader><CardTitle>Day notes</CardTitle></CardHeader>
        <CardContent className="space-y-3">
          {finalized ? (
            <p className="text-sm text-muted-foreground">{record.notes ?? "No notes recorded."}</p>
          ) : (
            <>
              <Label htmlFor="day-notes" className="sr-only">Day notes</Label>
              <Input
                id="day-notes"
                value={notes}
                maxLength={500}
                placeholder="Optional notes for this day"
                onChange={(event) => setNotes(event.target.value)}
              />
              <Button
                size="sm"
                variant="outline"
                disabled={saveNotes.isPending || notes.trim() === (record.notes ?? "")}
                onClick={() =>
                  saveNotes.mutate(
                    { date, notes: notes.trim() || null },
                    {
                      onSuccess: () => toast.success("Notes saved"),
                      onError: (error) => toast.error(error.message),
                    }
                  )
                }
              >
                Save notes
              </Button>
            </>
          )}
        </CardContent>
      </Card>

      {canFinalize && <DayEarningsStrip date={record.businessDate} />}

      {canFinalize && (
        <div className="flex flex-wrap items-end gap-4 rounded-md border p-4">
          {!finalized && (
            <>
              <div className="min-w-56 flex-1 space-y-1">
                <Label htmlFor="finalized-by">Finalized by</Label>
                <Input
                  id="finalized-by"
                  value={finalizedBy}
                  maxLength={100}
                  placeholder="Your name"
                  onChange={(event) => setFinalizedBy(event.target.value)}
                />
              </div>
              <RequirePermission permission="finalize_day" action="finalize the day book">
                <Button onClick={handleFinalize} disabled={finalize.isPending || !finalizedBy.trim()}>
                  Finalize day <span className="ml-1 text-xs opacity-70">(Ctrl+Enter)</span>
                </Button>
              </RequirePermission>
            </>
          )}
          {finalized && (
            <AlertDialog>
              <AlertDialogTrigger asChild>
                <Button variant="outline"><RotateCcw /> Reopen day</Button>
              </AlertDialogTrigger>
              <AlertDialogContent>
                <AlertDialogHeader>
                  <AlertDialogTitle>Reopen this day?</AlertDialogTitle>
                  <AlertDialogDescription>
                    The Day Book becomes editable again and totals will recalculate. The reason is kept for audit.
                  </AlertDialogDescription>
                </AlertDialogHeader>
                <div className="space-y-2 py-2">
                  <Label htmlFor="reopen-reason">Reason</Label>
                  <Input
                    id="reopen-reason"
                    value={reason}
                    maxLength={300}
                    placeholder="e.g. Late electricity bill"
                    onChange={(event) => setReason(event.target.value)}
                  />
                </div>
                <AlertDialogFooter>
                  <AlertDialogCancel onClick={() => setReason("")}>Cancel</AlertDialogCancel>
                  <AlertDialogAction
                    disabled={reopen.isPending || !reason.trim()}
                    onClick={() =>
                      reopen.mutate(
                        { date, input: { reason: reason.trim() } },
                        {
                          onSuccess: () => {
                            toast.success("Day reopened");
                            setReason("");
                          },
                          onError: (error) => toast.error(error.message),
                        }
                      )
                    }
                  >
                    Reopen
                  </AlertDialogAction>
                </AlertDialogFooter>
              </AlertDialogContent>
            </AlertDialog>
          )}
        </div>
      )}

      <p className="text-xs text-muted-foreground">
        <Link to="/income" className="underline">Record misc income</Link> ·{" "}
        <Link to="/expenses" className="underline">Record an expense</Link>
        {canFinalize && (
          <>
            {" · "}
            <Link to="/payroll" className="underline">Record payroll</Link>
          </>
        )}
      </p>
    </PageContainer>
  );
}
