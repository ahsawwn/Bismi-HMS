import { NewPatientSection } from "@/features/patients/components/registration/NewPatientSection";
import { PatientCard } from "@/features/patients/components/registration/PatientCard";
import { PatientSearch } from "@/features/patients/components/registration/PatientSearch";
import { OpenVisitNotice } from "@/features/reception/components/OpenVisitNotice";
import { Button } from "@/shared/components/ui/button";
import type { WalkinLabFlow } from "../hooks/useWalkinLabFlow";

/** Same find-or-create as New visit: CNIC first, conflicts explained, never merged. */
export function WalkinPatientStep({ flow, onLeave }: { flow: WalkinLabFlow; onLeave: () => void }) {
  const { patient, registration, openVisit } = flow;
  return (
    <div className="space-y-4">
      {patient ? (
        <PatientCard patient={patient}>
          <Button type="button" size="sm" variant="outline" onClick={() => flow.setPatient(null)}>
            Change
          </Button>
        </PatientCard>
      ) : (
        <PatientSearch registration={registration} onSelect={flow.setPatient} />
      )}
      {patient && openVisit.data && (
        <OpenVisitNotice
          visit={openVisit.data}
          confirmed={flow.confirmed}
          onCreateAnother={flow.confirmSecondVisit}
          onLeave={onLeave}
        />
      )}
      {flow.creating && <NewPatientSection registration={registration} onUse={flow.setPatient} />}
    </div>
  );
}
