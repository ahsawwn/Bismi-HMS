import { Link, useNavigate, useParams } from "react-router-dom";
import { format } from "date-fns";
import { ArrowLeft, Check, CircleSlash, Printer, Receipt, RotateCcw, Trash2, Wallet } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { canAccess, DESK_ROLES } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { IvOrdersCard } from "@/features/iv/components/IvOrdersCard";
import { VisitNursingCard } from "@/features/nursing/components/VisitNursingCard";
import { VisitBloodCard } from "@/features/bloodbank/components/VisitBloodCard";
import { VisitSurgeryCard } from "@/features/ot/components/VisitSurgeryCard";
import { VisitDocumentsCard } from "@/features/documents/components/VisitDocumentsCard";
import { PrintIvSlipButton } from "@/features/iv/components/PrintIvSlipButton";
import { WalkinReceiptButton } from "@/features/walkin-lab/components/WalkinReceiptButton";
import { useVisitIvRecordings } from "@/features/iv/hooks/useIv";
import { LabsCard } from "@/features/labs/components/LabsCard";
import { StockMovementDialog } from "@/features/pharmacy/components/StockMovementDialog";
import { PrescriptionsCard } from "@/features/prescriptions/components/PrescriptionsList";
import {
  printInvoiceDocument,
  printThermalDocument,
  type InvoiceFormat,
} from "@/features/reception/api/thermalApi";
import { PrintPacketButton } from "@/features/reports/components/PrintPacketButton";
import { printErrorToast } from "@/shared/lib/printError";
import { usePrintPreferences } from "@/features/settings/hooks/useSettings";
import { useShifts } from "@/features/shifts/hooks/useShifts";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { ChargesCard } from "./components/ChargesCard";
import { useDeleteVisit, useSetVisitStatus, useVisit } from "./hooks/useVisits";
import type { VisitStatus } from "./schemas/visitSchema";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function VisitDetailPage() {
  const { id } = useParams();
  const navigate = useNavigate();
  const visitId = Number(id);
  const { user } = useAuth();
  const { canViewBilling, canPrintPackets, canDelete } = usePermissions();
  const canPrintReceipt = canAccess(user?.role, DESK_ROLES);
  // set_visit_status is a desk/billing action (it can trigger invoice
  // numbering) gated to Capability::Desk on the backend; doctors have no
  // path to that capability (see Capability::ceiling), so the button must
  // not be shown to them — it would 403 on every click.
  const canChangeStatus = canAccess(user?.role, DESK_ROLES);
  const preferences = usePrintPreferences(canPrintReceipt);
  const visit = useVisit(visitId);
  const ivOrders = useVisitIvRecordings(visitId);
  const ivCount = ivOrders.data?.length ?? 0;
  const shifts = useShifts();
  const setStatus = useSetVisitStatus();
  const deleteVisit = useDeleteVisit();

  if (!Number.isInteger(visitId) || visitId <= 0) {
    return <p className="text-sm text-destructive">Invalid visit ID.</p>;
  }
  if (visit.isPending || shifts.isPending) {
    return <div className="space-y-6"><Skeleton className="h-9 w-40" /><Skeleton className="h-64 w-full rounded-xl" /><Skeleton className="h-64 w-full rounded-xl" /></div>;
  }
  if (visit.isError || !visit.data) {
    return <p className="text-sm text-destructive">{visit.error?.message ?? "Visit not found"}</p>;
  }

  const detail = visit.data;
  const shift = shifts.data?.find((item) => item.id === detail.shiftId);
  const readOnly = Boolean(shift?.closedAt) || detail.status === "cancelled";

  async function printWithFeedback(action: () => Promise<void>, label: string) {
    try {
      await action();
      toast.success(`${label} sent to the printer`);
    } catch (error) {
      printErrorToast(error, navigate);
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
              <h1 className="text-2xl font-semibold tracking-tight md:text-[28px] md:leading-9">{detail.patientName}</h1>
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
        <CardContent className="flex flex-wrap items-center gap-2 border-b pb-5">
          {canChangeStatus && !readOnly && detail.status !== "completed" && (
            <Button size="sm" onClick={() => changeStatus("completed")} loading={setStatus.isPending}>
              <Check /> Mark completed
            </Button>
          )}
          {canChangeStatus && !readOnly && detail.status !== "cancelled" && (
            <Button size="sm" variant="outline" onClick={() => changeStatus("cancelled")} loading={setStatus.isPending}>
              <CircleSlash /> Cancel visit
            </Button>
          )}
          {canChangeStatus && !readOnly && detail.status !== "open" && (
            <Button size="sm" variant="outline" onClick={() => changeStatus("open")} loading={setStatus.isPending}>
              <RotateCcw /> Reopen
            </Button>
          )}
          {canPrintReceipt && detail.visitType !== "walkin_lab" && (
            <Button
              size="sm"
              variant="outline"
              onClick={() => void printWithFeedback(() => printThermalDocument(visitId, "token"), "Token slip")}
            >
              <Printer /> Print token slip
            </Button>
          )}
          {canPrintReceipt && ivCount > 0 && <PrintIvSlipButton visitId={visitId} count={ivCount} />}
          {canPrintReceipt && detail.visitType === "walkin_lab" && <WalkinReceiptButton visitId={visitId} />}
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
          {canViewBilling && detail.patientId !== null && (
            <Button size="sm" variant="link" asChild>
              <Link to={`/patients/${detail.patientId}/billing`}>
                <Wallet /> View full billing
              </Link>
            </Button>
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
                    All charges and clinical records on this visit will be removed. This cannot be undone.
                    A visit that ever took a payment cannot be deleted.
                  </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                  <AlertDialogCancel>Cancel</AlertDialogCancel>
                  <AlertDialogAction
                    variant="destructive"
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
        <CardContent className="grid gap-4 text-sm sm:grid-cols-2 xl:grid-cols-4">
          <Info label="Doctor" value={detail.doctorName ?? "Not assigned"} />
          <Info label="Phone" value={detail.patientPhone ?? "—"} />
          <Info label="Age" value={detail.patientAge === null ? "—" : String(detail.patientAge)} />
          <Info label="Gender" value={detail.patientGender ?? "—"} />
          {detail.notes && <Info label="Reception notes" value={detail.notes} />}
        </CardContent>
      </Card>

      {canViewBilling && <ChargesCard visit={detail} readOnly={readOnly} />}

      <Card>
        <CardContent>
          <PrescriptionsCard visitId={visitId} readOnly={readOnly} />
        </CardContent>
      </Card>

      <Card>
        <CardContent>
          <LabsCard visitId={visitId} readOnly={readOnly} />
        </CardContent>
      </Card>

      {ivCount > 0 && (
        <Card>
          <CardContent>
            <IvOrdersCard visitId={visitId} canPrint={canPrintReceipt} />
          </CardContent>
        </Card>
      )}

      <VisitNursingCard visitId={visitId} />

      <VisitBloodCard visitId={visitId} open={detail.status !== "cancelled"} />

      <VisitSurgeryCard visitId={visitId} open={detail.status === "open"} />

      <VisitDocumentsCard visitId={visitId} />

      {canViewBilling && (
        <Card>
          <CardContent className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h3 className="text-lg font-semibold">Pharmacy</h3>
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
