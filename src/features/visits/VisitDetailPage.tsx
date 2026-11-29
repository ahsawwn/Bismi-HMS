import { useNavigate, useParams } from "react-router-dom";
import { format } from "date-fns";
import { ArrowLeft, Check, CircleSlash, Printer, Receipt, RotateCcw, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { canAccess, DESK_ROLES } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { LabsCard } from "@/features/labs/components/LabsCard";
import { StockMovementDialog } from "@/features/pharmacy/components/StockMovementDialog";
import { PrescriptionsCard } from "@/features/prescriptions/components/PrescriptionsList";
import {
  printInvoiceDocument,
  printThermalDocument,
  type InvoiceFormat,
} from "@/features/reception/api/thermalApi";
import { PrintPacketButton } from "@/features/reports/components/PrintPacketButton";
import { usePrintPreferences } from "@/features/settings/hooks/useSettings";
import { useShifts } from "@/features/shifts/hooks/useShifts";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { formatMoney } from "@/shared/lib/utils";
import { AddChargeDialog } from "./components/AddChargeDialog";
import {
  useDeleteVisit, useDeleteVisitCharge, useSetVisitStatus, useVisit,
} from "./hooks/useVisits";
import type { VisitStatus } from "./schemas/visitSchema";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function VisitDetailPage() {
  const { id } = useParams();
  const navigate = useNavigate();
  const visitId = Number(id);
  const { user } = useAuth();
  const { canViewBilling, canPrintPackets, canDelete } = usePermissions();
  const canPrintReceipt = canAccess(user?.role, DESK_ROLES);
  const preferences = usePrintPreferences(canPrintReceipt);
  const visit = useVisit(visitId);
  const shifts = useShifts();
  const setStatus = useSetVisitStatus();
  const deleteCharge = useDeleteVisitCharge();
  const deleteVisit = useDeleteVisit();

  if (!Number.isInteger(visitId) || visitId <= 0) {
    return <p className="text-sm text-destructive">Invalid visit ID.</p>;
  }
  if (visit.isPending || shifts.isPending) {
    return <div className="space-y-4"><Skeleton className="h-8 w-64" /><Skeleton className="h-48 w-full" /></div>;
  }
  if (visit.isError || !visit.data) {
    return <p className="text-sm text-destructive">{visit.error?.message ?? "Visit not found"}</p>;
  }

  const detail = visit.data;
  const charges = detail.charges ?? [];
  const shift = shifts.data?.find((item) => item.id === detail.shiftId);
  const readOnly = Boolean(shift?.closedAt) || detail.status === "cancelled";

  async function printWithFeedback(action: () => Promise<void>, label: string) {
    try {
      await action();
      toast.success(`${label} sent to the printer`);
    } catch (error) {
      toast.error(error instanceof Error ? error.message : `Could not print ${label.toLowerCase()}`);
    }
  }

  function changeStatus(status: VisitStatus) {
    setStatus.mutate(
      { id: visitId, input: { status } },
      {
        onSuccess: async () => {
          toast.success(`Visit marked ${status}`);
          if (status !== "completed" || !canPrintReceipt || !preferences.data?.autoInvoiceReceipt) {
            return;
          }
          try {
            await printThermalDocument(visitId, "invoice");
            toast.success("Invoice receipt sent to the printer");
          } catch (error) {
            toast.error(
              error instanceof Error ? error.message : "Could not print the invoice receipt"
            );
          }
        },
        onError: (error) => toast.error(error.message),
      }
    );
  }

  return (
    <PageContainer max="wide">
      <Button variant="ghost" size="sm" onClick={() => navigate("/visits")}>
        <ArrowLeft /> Back to visits
      </Button>

      <Card>
        <CardHeader>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <CardTitle className="text-xl">{detail.patientName}</CardTitle>
              <p className="text-sm text-muted-foreground">
                Visit #{detail.id} · {format(new Date(detail.createdAt), "dd MMM yyyy, h:mm a")}
              </p>
            </div>
            <div className="flex flex-wrap items-center justify-end gap-3">
              <Badge className="capitalize" variant={detail.status === "open" ? "default" : "secondary"}>
                {detail.status}
              </Badge>
              {canPrintPackets && <PrintPacketButton visitId={visitId} />}
            </div>
          </div>
        </CardHeader>
        <CardContent className="grid gap-4 text-sm sm:grid-cols-2">
          <Info label="Doctor" value={detail.doctorName ?? "Not assigned"} />
          <Info label="Phone" value={detail.patientPhone ?? "—"} />
          <Info label="Age" value={detail.patientAge === null ? "—" : String(detail.patientAge)} />
          <Info label="Gender" value={detail.patientGender ?? "—"} />
          {detail.notes && <Info label="Reception notes" value={detail.notes} />}
        </CardContent>
        <CardContent className="flex flex-wrap gap-2">
          {!readOnly && detail.status !== "completed" && (
            <Button size="sm" onClick={() => changeStatus("completed")} loading={setStatus.isPending}>
              <Check /> Mark completed
            </Button>
          )}
          {!readOnly && detail.status !== "cancelled" && (
            <Button size="sm" variant="outline" onClick={() => changeStatus("cancelled")} loading={setStatus.isPending}>
              <CircleSlash /> Cancel visit
            </Button>
          )}
          {!readOnly && detail.status !== "open" && (
            <Button size="sm" variant="outline" onClick={() => changeStatus("open")} loading={setStatus.isPending}>
              <RotateCcw /> Reopen
            </Button>
          )}
          {canPrintReceipt && (
            <Button
              size="sm"
              variant="outline"
              onClick={() => void printWithFeedback(() => printThermalDocument(visitId, "token"), "Token slip")}
            >
              <Printer /> Print token slip
            </Button>
          )}
          {canViewBilling && detail.invoiceNumber && (
            <>
              {(["80mm", "half-a4"] as const).map((format: InvoiceFormat) => (
                <Button
                  key={format}
                  size="sm"
                  variant="outline"
                  onClick={() => void printWithFeedback(
                    () => printInvoiceDocument(visitId, format),
                    `${format} invoice`
                  )}
                >
                  <Receipt /> Print {format === "80mm" ? "80mm" : "half-A4"} invoice
                </Button>
              ))}
            </>
          )}
          {canDelete && (
            <AlertDialog>
              <AlertDialogTrigger asChild>
                <Button size="sm" variant="ghost" className="ml-auto text-destructive">
                  <Trash2 /> Delete visit
                </Button>
              </AlertDialogTrigger>
              <AlertDialogContent>
                <AlertDialogHeader>
                  <AlertDialogTitle>Delete this visit?</AlertDialogTitle>
                  <AlertDialogDescription>
                    "All charges and clinical records on this visit will be removed. This cannot be undone."
                  </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                  <AlertDialogCancel>Cancel</AlertDialogCancel>
                  <AlertDialogAction
                    onClick={() =>
                      deleteVisit.mutate(visitId, {
                        onSuccess: () => {
                          toast.success("Visit deleted");
                          navigate("/visits");
                        },
                        onError: (error) => toast.error(error.message),
                      })
                    }
                  >
                    Delete
                  </AlertDialogAction>
                </AlertDialogFooter>
              </AlertDialogContent>
            </AlertDialog>
          )}
        </CardContent>
      </Card>

      {canViewBilling && (
        <Card>
          <CardHeader>
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div>
                <CardTitle>Charges</CardTitle>
                <p className="text-sm text-muted-foreground">Total {formatMoney(detail.totalPaise ?? 0)}</p>
              </div>
              {!readOnly && <AddChargeDialog visitId={visitId} />}
            </div>
          </CardHeader>
          <CardContent className="space-y-2">
            {readOnly && (
              <p className="rounded-md bg-muted p-3 text-xs text-muted-foreground">
                This visit is read-only because its shift is closed or the visit was cancelled.
              </p>
            )}
            {charges.length === 0 && (
              <p className="py-6 text-center text-sm text-muted-foreground">No charges yet.</p>
            )}
            {charges.map((charge) => (
              <div key={charge.id} className="flex flex-wrap items-center gap-3 rounded-md border p-3 text-sm">
                <Badge variant="outline" className="capitalize">{charge.category.replace("_", " ")}</Badge>
                <span className="font-medium">{charge.description}</span>
                <span className="text-xs capitalize text-muted-foreground">{charge.paidMethod ?? "unpaid"}</span>
                <span className="ml-auto font-medium tabular-nums">{formatMoney(charge.amountPaise)}</span>
                {!readOnly && canDelete && (
                  <AlertDialog>
                    <AlertDialogTrigger asChild>
                      <Button variant="ghost" size="icon-sm" aria-label={`Delete ${charge.description}`}>
                        <Trash2 />
                      </Button>
                    </AlertDialogTrigger>
                    <AlertDialogContent>
                      <AlertDialogHeader>
                        <AlertDialogTitle>Delete charge?</AlertDialogTitle>
                        <AlertDialogDescription>Remove {charge.description} from this visit.</AlertDialogDescription>
                      </AlertDialogHeader>
                      <AlertDialogFooter>
                        <AlertDialogCancel>Cancel</AlertDialogCancel>
                        <AlertDialogAction
                          onClick={() =>
                            deleteCharge.mutate(charge.id, {
                              onSuccess: () => toast.success("Charge deleted"),
                              onError: (error) => toast.error(error.message),
                            })
                          }
                        >
                          Delete
                        </AlertDialogAction>
                      </AlertDialogFooter>
                    </AlertDialogContent>
                  </AlertDialog>
                )}
              </div>
            ))}
          </CardContent>
        </Card>
      )}

      <Card>
        <CardContent className="pt-6">
          <PrescriptionsCard visitId={visitId} readOnly={readOnly} />
        </CardContent>
      </Card>

      <Card>
        <CardContent className="pt-6">
          <LabsCard visitId={visitId} readOnly={readOnly} />
        </CardContent>
      </Card>

      {canViewBilling && (
        <Card>
          <CardContent className="flex flex-wrap items-center justify-between gap-3 pt-6">
            <div>
              <h3 className="text-sm font-medium">Pharmacy</h3>
              <p className="text-xs text-muted-foreground">
                Dispensing posts a cash income to the open shift.
              </p>
            </div>
            {!readOnly && (
              <StockMovementDialog visitId={visitId} label="Dispense medicine" />
            )}
          </CardContent>
        </Card>
      )}
    </PageContainer>
  );
}

function Info({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <p className="text-xs text-muted-foreground">{label}</p>
      <p className="font-medium">{value}</p>
    </div>
  );
}
