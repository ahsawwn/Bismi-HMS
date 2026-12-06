import { Search, UserPlus } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import type { PatientRegistration } from "../../hooks/usePatientRegistration";
import { useRecentPatients } from "../../hooks/usePatients";
import type { Patient } from "../../schemas/patientSchema";
import { PatientCard, patientLine } from "./PatientCard";

const KIND_LABEL = { cnic: "CNIC", phone: "Phone" } as const;

/** The one search box: 13 digits is a CNIC, 03… a phone, anything else a name. */
export function PatientSearch({
  registration,
  onSelect,
}: {
  registration: PatientRegistration;
  onSelect: (patient: Patient) => void;
}) {
  const { query, setQuery, kind, matches, notFound, searching, error, creating } = registration;
  const recent = useRecentPatients(false);
  const exact = kind === "cnic" && matches.length === 1 ? matches[0] : null;
  const idle = query.trim().length < 2;

  return (
    <div className="space-y-3">
      <div className="relative">
        <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
        <Input
          autoFocus
          value={query}
          maxLength={100}
          autoComplete="off"
          aria-label="Search patients by CNIC, phone or name"
          placeholder="Search by CNIC, phone, or name…"
          className="pr-20 pl-9 pointer-coarse:h-11 pointer-coarse:text-base"
          onChange={(event) => setQuery(event.target.value)}
          onKeyDown={(event) => {
            if (event.key !== "Enter") return;
            // Enter picks the only match; it must not submit the form around it.
            event.preventDefault();
            if (matches.length === 1) onSelect(matches[0]);
          }}
        />
        {(kind === "cnic" || kind === "phone") && (
          <Badge variant="secondary" className="absolute top-1/2 right-3 -translate-y-1/2">
            {KIND_LABEL[kind]}
          </Badge>
        )}
      </div>

      {error && <p className="text-sm text-destructive">{error.message}</p>}
      {searching && <p className="text-sm text-muted-foreground">Searching…</p>}
      {notFound && (
        <p className="text-sm text-muted-foreground">
          No patient found{kind === "cnic" ? " with this CNIC" : kind === "phone" ? " with this phone" : ""}.
          Register them below.
        </p>
      )}

      {exact ? (
        <PatientCard patient={exact} className="border-primary/50 bg-primary/5">
          <Button type="button" onClick={() => onSelect(exact)}>
            Use this patient
          </Button>
        </PatientCard>
      ) : (
        matches.length > 0 && (
          <ul className="max-h-60 divide-y overflow-y-auto rounded-lg border" aria-label="Matching patients">
            {matches.map((patient) => (
              <li key={patient.id}>
                <button
                  type="button"
                  onClick={() => onSelect(patient)}
                  className="flex w-full flex-wrap items-baseline gap-x-3 px-3 py-2 text-left text-sm hover:bg-accent focus-visible:bg-accent focus-visible:outline-none"
                >
                  <span className="font-medium">{patient.name}</span>
                  <span className="text-xs text-muted-foreground">{patientLine(patient)}</span>
                  <span className="tabular ml-auto text-xs text-muted-foreground">{patient.cnic}</span>
                </button>
              </li>
            ))}
          </ul>
        )
      )}

      {idle && !creating && (recent.data?.length ?? 0) > 0 && (
        <div className="flex flex-wrap items-center gap-1.5">
          <span className="text-xs text-muted-foreground">Recent</span>
          {recent.data?.slice(0, 5).map((patient) => (
            <Button
              key={patient.id}
              type="button"
              size="sm"
              variant="outline"
              className="h-8"
              title={[patient.cnic, patient.phone].filter(Boolean).join(" · ")}
              onClick={() => onSelect(patient)}
            >
              {patient.name}
            </Button>
          ))}
        </div>
      )}

      {!creating && (
        <Button type="button" size="sm" variant="ghost" onClick={registration.startCreating}>
          <UserPlus /> Create new patient
        </Button>
      )}
    </div>
  );
}
