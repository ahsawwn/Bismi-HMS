import { format, parseISO } from "date-fns";
import { Pill, Trash2 } from "lucide-react";
import { toast } from "sonner";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import {
  useDeletePrescription,
  usePatientPrescriptions,
  useVisitPrescriptions,
} from "../hooks/usePrescriptions";
import { PrescriptionDialog } from "./PrescriptionDialog";

export function PrescriptionsList({
  visitId,
  patientId,
  readOnly = false,
}: {
  visitId?: number;
  patientId?: number;
  readOnly?: boolean;
}) {
  const byVisit = useVisitPrescriptions(visitId ?? 0);
  const byPatient = usePatientPrescriptions(patientId ?? 0);
  const query = visitId ? byVisit : byPatient;
  const remove = useDeletePrescription();

  if (query.isPending) {
    return <Skeleton className="h-24 w-full" />;
  }
  if (query.isError) {
    return <p className="text-sm text-destructive">{query.error.message}</p>;
  }
  if (query.data.length === 0) {
    return (
      <p className="py-6 text-center text-sm text-muted-foreground">
        No prescriptions recorded yet.
      </p>
    );
  }

  return (
    <div className="space-y-3">
      {query.data.map((prescription) => (
        <div key={prescription.id} className="space-y-3 rounded-md border p-3">
          <div className="flex flex-wrap items-center gap-2">
            <Badge variant="outline">
              {format(parseISO(prescription.createdAt), "dd MMM yyyy, h:mm a")}
            </Badge>
            {prescription.doctorName && (
              <span className="text-sm font-medium">{prescription.doctorName}</span>
            )}
            <div className="ml-auto flex items-center gap-1">
              <PrescriptionDialog
                visitId={prescription.visitId}
                prescription={prescription}
                readOnly={readOnly}
              />
              {!readOnly && (
                <AlertDialog>
                  <AlertDialogTrigger asChild>
                    <Button size="icon-sm" variant="ghost" aria-label="Delete prescription">
                      <Trash2 />
                    </Button>
                  </AlertDialogTrigger>
                  <AlertDialogContent>
                    <AlertDialogHeader>
                      <AlertDialogTitle>Delete this prescription?</AlertDialogTitle>
                      <AlertDialogDescription>
                        All recorded medicines will be removed. This cannot be undone.
                      </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                      <AlertDialogCancel>Cancel</AlertDialogCancel>
                      <AlertDialogAction
                        variant="destructive"
                        onClick={() =>
                          remove.mutate(prescription.id, {
                            onSuccess: () => toast.success("Prescription deleted"),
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
          </div>

          {(prescription.complaints || prescription.diagnosis || prescription.advice || prescription.followUpOn) && (
            <div className="grid gap-2 text-sm sm:grid-cols-2">
              {prescription.complaints && <Info label="Complaints" value={prescription.complaints} />}
              {prescription.diagnosis && <Info label="Diagnosis" value={prescription.diagnosis} />}
              {prescription.advice && <Info label="Advice" value={prescription.advice} />}
              {prescription.followUpOn && (
                <Info
                  label="Follow-up"
                  value={format(parseISO(prescription.followUpOn), "dd MMM yyyy")}
                />
              )}
            </div>
          )}

          {prescription.items.length > 0 && (
            <div className="overflow-hidden rounded-md border">
              <table className="w-full text-sm">
                <thead className="bg-muted/50 text-xs text-muted-foreground">
                  <tr>
                    <th className="px-3 py-2 text-left">Medicine</th>
                    <th className="px-3 py-2 text-left">Dosage</th>
                    <th className="px-3 py-2 text-left">Frequency</th>
                    <th className="px-3 py-2 text-left">Duration</th>
                  </tr>
                </thead>
                <tbody>
                  {prescription.items.map((item) => (
                    <tr key={item.id} className="border-t">
                      <td className="px-3 py-2 font-medium">{item.medicineName}</td>
                      <td className="px-3 py-2">{item.dosage ?? "—"}</td>
                      <td className="px-3 py-2">{item.frequency ?? "—"}</td>
                      <td className="px-3 py-2">
                        {item.durationDays === null ? "—" : `${item.durationDays} days`}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      ))}
    </div>
  );
}

function Info({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <p className="text-xs text-muted-foreground">{label}</p>
      <p>{value}</p>
    </div>
  );
}

export function PrescriptionsCard({
  visitId,
  patientId,
  readOnly = false,
}: {
  visitId?: number;
  patientId?: number;
  readOnly?: boolean;
}) {
  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between gap-3">
        <div className="flex items-center gap-2">
          <Pill className="h-5 w-5 text-muted-foreground" />
          <h3 className="text-sm font-medium">Prescriptions</h3>
        </div>
        {visitId && !readOnly && <PrescriptionDialog visitId={visitId} />}
      </div>
      <PrescriptionsList visitId={visitId} patientId={patientId} readOnly={readOnly} />
    </div>
  );
}
