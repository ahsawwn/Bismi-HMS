import { useVisit } from "@/features/visits/hooks/useVisits";
import { Skeleton } from "@/shared/components/ui/skeleton";

/**
 * Read-only patient summary captured at reception. The doctor never re-enters
 * patient details; reception notes are shown here so the doctor's own
 * "Chief complaints" below is clearly a separate field.
 */
export function ConsultPatientBlock({ visitId }: { visitId: number }) {
  const visit = useVisit(visitId);
  if (visit.isPending) return <Skeleton className="h-14 w-full" />;
  if (visit.isError) return null;

  const v = visit.data;
  const facts = [
    v.patientAge != null ? `${v.patientAge} y` : null,
    v.patientGender ? v.patientGender[0].toUpperCase() + v.patientGender.slice(1) : null,
    v.patientPhone,
  ].filter(Boolean);

  return (
    <div className="space-y-1 rounded-xl bg-muted/50 p-4 text-sm">
      <p className="text-base font-semibold">
        {v.patientName}
        {facts.length > 0 && (
          <span className="text-sm font-normal text-muted-foreground"> · {facts.join(" · ")}</span>
        )}
      </p>
      {v.notes && (
        <p className="text-muted-foreground">
          <span className="font-medium text-foreground">Reception notes:</span> {v.notes}
        </p>
      )}
    </div>
  );
}
