import { useNavigate } from "react-router-dom";

import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import type { IdentityGuard } from "../../hooks/useIdentityGuard";
import type { Patient } from "../../schemas/patientSchema";
import { PatientCard } from "./PatientCard";

/**
 * Why this patient cannot be saved yet, with the records involved. Nothing is
 * ever merged: the desk picks a record, or an admin corrects the wrong one.
 * `onUse` is missing while editing, where no other record can be chosen.
 */
export function IdentityNotice({
  guard,
  onUse,
}: {
  guard: IdentityGuard;
  onUse?: (patient: Patient) => void;
}) {
  const navigate = useNavigate();
  const { verdict } = guard;
  const view = (patient: Patient) => (
    <Button type="button" size="sm" variant="link" onClick={() => navigate(`/patients/${patient.id}`)}>
      View full record
    </Button>
  );

  switch (verdict.kind) {
    case "clear":
      return null;
    case "checking":
      return <Skeleton className="h-16 w-full" />;
    case "exists":
      return (
        <Notice title={onUse ? "This patient already exists. Use them?" : "This CNIC belongs to another patient."}>
          <PatientCard patient={verdict.owner}>
            {view(verdict.owner)}
            {onUse && (
              <Button type="button" size="sm" onClick={() => onUse(verdict.owner)}>
                Use this patient
              </Button>
            )}
          </PatientCard>
        </Notice>
      );
    case "conflict":
      return (
        <Notice
          danger
          title={`This phone belongs to ${verdict.phoneOwner.name}, this CNIC belongs to ${verdict.cnicOwner.name}. Which is correct?`}
        >
          <p className="text-sm">
            Correct the CNIC or the phone. If both are right, ask an admin to fix the wrong record;
            this patient cannot be saved until then.
          </p>
          <PatientCard patient={verdict.phoneOwner}>{view(verdict.phoneOwner)}</PatientCard>
          <PatientCard patient={verdict.cnicOwner}>{view(verdict.cnicOwner)}</PatientCard>
        </Notice>
      );
    case "shared":
      return (
        <Notice title={`This phone is used by ${verdict.owner.name}. Same person?`}>
          <PatientCard patient={verdict.owner}>
            {onUse && (
              <Button type="button" size="sm" onClick={() => onUse(verdict.owner)}>
                Yes, same person
              </Button>
            )}
            <Button type="button" size="sm" variant="outline" onClick={guard.confirmDifferentPerson}>
              No, different person
            </Button>
          </PatientCard>
          {verdict.others > 0 && (
            <p className="text-xs text-muted-foreground">
              {verdict.others} more {verdict.others === 1 ? "patient shares" : "patients share"} this
              phone; search the number above to see them.
            </p>
          )}
        </Notice>
      );
  }
}

function Notice({
  title,
  danger = false,
  children,
}: {
  title: string;
  danger?: boolean;
  children: React.ReactNode;
}) {
  return (
    <div
      role="alert"
      className={
        danger
          ? "space-y-2 rounded-lg border border-destructive/50 bg-destructive/10 p-3"
          : "space-y-2 rounded-lg border border-primary/40 bg-primary/5 p-3"
      }
    >
      <p className="text-sm font-medium">{title}</p>
      {children}
    </div>
  );
}
