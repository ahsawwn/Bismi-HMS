import { FlaskConical } from "lucide-react";

import { Skeleton } from "@/shared/components/ui/skeleton";
import {
  usePatientLabOrders,
  useVisitLabOrders,
} from "../hooks/useLabs";
import { LabOrderCard } from "./LabOrderCard";
import { NewLabOrderDialog } from "./NewLabOrderDialog";

export function LabsCard({
  visitId,
  patientId,
  readOnly = false,
}: {
  visitId?: number;
  patientId?: number;
  readOnly?: boolean;
}) {
  const byVisit = useVisitLabOrders(visitId ?? 0);
  const byPatient = usePatientLabOrders(patientId ?? 0);
  const query = visitId ? byVisit : byPatient;

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between gap-3">
        <div className="flex items-center gap-2">
          <FlaskConical className="h-5 w-5 text-muted-foreground" />
          <h3 className="text-sm font-medium">Lab orders</h3>
        </div>
        {visitId && <NewLabOrderDialog visitId={visitId} readOnly={readOnly} />}
      </div>
      {query.isPending ? (
        <Skeleton className="h-24 w-full" />
      ) : query.isError ? (
        <p className="text-sm text-destructive">{query.error.message}</p>
      ) : query.data.length === 0 ? (
        <p className="py-6 text-center text-sm text-muted-foreground">
          No lab orders recorded yet.
        </p>
      ) : (
        <div className="space-y-3">
          {query.data.map((order) => (
            <LabOrderCard key={order.id} order={order} />
          ))}
        </div>
      )}
    </div>
  );
}
