import { useState } from "react";
import { AlertTriangle, Pencil, Phone, Printer, Wallet } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { hasCapability } from "@/features/auth/lib/permissions";
import { useBillingSummary } from "@/features/patient-billing/hooks/usePatientBilling";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { NewVisitDialog } from "@/features/visits/components/NewVisitDialog";
import { Alert, AlertTitle, AlertDescription } from "@/shared/components/ui/alert";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { CopyText } from "@/shared/components/ui/copy-text";
import { formatMoney } from "@/shared/lib/utils";
import { printPatientSummary } from "../../api/patientApi";
import type { Patient } from "../../schemas/patientSchema";
import { EditPatientDialog } from "../EditPatientDialog";

/** Who this is, always in view above the tabs, with the desk's actions. */
export function PatientHeader({ patient, onOpenBilling }: { patient: Patient; onOpenBilling: () => void }) {
  const { user } = useAuth();
  const isDesk = hasCapability(user, "desk");
  const { canViewBilling } = usePermissions();
  const billing = useBillingSummary(patient.id, canViewBilling);
  const owed = billing.data?.outstandingPaise ?? 0;
  const [editing, setEditing] = useState(false);
  const [printing, setPrinting] = useState(false);

  async function print() {
    setPrinting(true);
    try {
      await printPatientSummary(patient.id);
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not open the summary");
    } finally {
      setPrinting(false);
    }
  }

  const age = patient.ageYears === null ? null : `${patient.ageYears} years`;
  return (
    <header className="space-y-3">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0 space-y-1.5">
          <h1 className="text-2xl font-semibold tracking-tight">{patient.name}</h1>
          <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-sm text-muted-foreground">
            <span className="tabular">#{patient.id}</span>
            {patient.cnic ? (
              <CopyText value={patient.cnic} label="CNIC" />
            ) : (
              <span>No CNIC{patient.cnicReason ? `: ${patient.cnicReason}` : ""}</span>
            )}
            {patient.phone && (
              <span className="inline-flex items-center gap-1.5">
                <a
                  href={`tel:${patient.phone.replace(/[^\d+]/g, "")}`}
                  aria-label={`Call ${patient.phone}`}
                  className="rounded-sm hover:text-foreground"
                >
                  <Phone className="size-3.5" aria-hidden="true" />
                </a>
                <CopyText value={patient.phone} label="phone" />
              </span>
            )}
            {patient.gender && <span className="capitalize">{patient.gender}</span>}
            {age && <span>{age}</span>}
            {patient.bloodGroup && <Badge variant="outline">{patient.bloodGroup}</Badge>}
          </div>
        </div>
        {(isDesk || canViewBilling) && (
          <div className="flex flex-wrap gap-2">
            {canViewBilling && (
              <Button size="sm" variant="outline" onClick={onOpenBilling}>
                <Wallet /> Billing
                {owed > 0 && (
                  <Badge variant="destructive" className="tabular" aria-label={`Outstanding ${formatMoney(owed)}`}>
                    {formatMoney(owed)}
                  </Badge>
                )}
              </Button>
            )}
            {isDesk && (
              <>
                <NewVisitDialog patient={patient} />
                <Button size="sm" variant="outline" onClick={() => setEditing(true)}>
                  <Pencil /> Edit Patient
                </Button>
                <Button size="sm" variant="outline" loading={printing} onClick={() => void print()}>
                  <Printer /> Print Summary
                </Button>
              </>
            )}
          </div>
        )}
      </div>
      {patient.allergies && (
        <Alert variant="destructive">
          <AlertTitle className="flex items-center gap-2">
            <AlertTriangle className="size-4" aria-hidden="true" /> Allergies
          </AlertTitle>
          <AlertDescription>{patient.allergies}</AlertDescription>
        </Alert>
      )}
      {editing && <EditPatientDialog patient={patient} onOpenChange={() => setEditing(false)} />}
    </header>
  );
}
