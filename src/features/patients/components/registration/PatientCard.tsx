import type { ReactNode } from "react";
import { UserRound } from "lucide-react";

import { cn } from "@/shared/lib/utils";
import { PatientCnic } from "@/shared/components/ui/copy-text";
import type { Patient } from "../../schemas/patientSchema";

/** "female · 32 years · 0300-1234567" */
export function patientLine(patient: Patient): string {
  const age = patient.ageYears === null ? null : `${patient.ageYears} years`;
  return [patient.gender, age, patient.phone].filter(Boolean).join(" · ");
}

/** One patient, recognisable at a glance, with the actions for this moment. */
export function PatientCard({
  patient,
  className,
  children,
}: {
  patient: Patient;
  className?: string;
  children?: ReactNode;
}) {
  return (
    <div className={cn("flex flex-wrap items-center gap-3 rounded-lg border bg-card p-3", className)}>
      <div className="flex size-9 shrink-0 items-center justify-center rounded-full bg-muted">
        <UserRound className="size-4 text-muted-foreground" aria-hidden="true" />
      </div>
      <div className="min-w-0 flex-1">
        <p className="truncate font-medium">
          {patient.name} <span className="text-xs text-muted-foreground">#{patient.id}</span>
        </p>
        <p className="text-xs text-muted-foreground">{patientLine(patient)}</p>
        <PatientCnic cnic={patient.cnic} />
      </div>
      {children && <div className="flex flex-wrap items-center gap-2">{children}</div>}
    </div>
  );
}
