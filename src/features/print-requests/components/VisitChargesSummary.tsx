import { ChargeBalance } from "@/features/payments/components/ChargeBalance";
import { useVisit } from "@/features/visits/hooks/useVisits";

/** What the patient has paid and still owes, before the bill is handed over. */
export function VisitChargesSummary({ visitId }: { visitId: number }) {
  const visit = useVisit(visitId);
  const charges = visit.data?.charges ?? [];
  if (visit.isError) return <p className="text-xs text-destructive">{visit.error.message}</p>;
  if (charges.length === 0) return null;
  return (
    <ul className="basis-full space-y-1 border-t pt-2 text-xs">
      {charges.map((charge) => (
        <li key={charge.id} className="flex flex-wrap items-center gap-x-2 gap-y-1">
          <span className="font-medium">{charge.description}</span>
          <ChargeBalance charge={charge} />
        </li>
      ))}
    </ul>
  );
}
