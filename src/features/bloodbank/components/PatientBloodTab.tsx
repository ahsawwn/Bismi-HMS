import { Skeleton } from "@/shared/components/ui/skeleton";
import { usePatientBlood } from "../hooks/useBloodBank";
import { BloodHistory } from "./BloodHistory";

/** Patient page "Blood": every request across the patient's visits. */
export function PatientBloodTab({ patientId }: { patientId: number }) {
  const blood = usePatientBlood(patientId);
  if (blood.isPending) return <Skeleton className="h-24 w-full" />;
  if (blood.isError) return <p className="text-sm text-destructive">{blood.error.message}</p>;
  return <BloodHistory blood={blood.data} />;
}
