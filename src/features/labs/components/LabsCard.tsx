import { FlaskConical } from "lucide-react";
import { Link } from "react-router-dom";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { canAccess, LAB_ROLES, VIAL_ROLES } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { CollectSamplesDialog } from "@/features/vials/components/CollectSamplesDialog";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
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
  const { canCollect } = usePermissions();
  const { user } = useAuth();
  const live = (query.data ?? []).some((order) => order.status !== "cancelled");
  const drawsTubes = Boolean(visitId) && live && canAccess(user?.role, VIAL_ROLES);

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between gap-3">
        <div className="flex items-center gap-2">
          <FlaskConical className="h-5 w-5 text-muted-foreground" />
          <h3 className="text-sm font-medium">Lab orders</h3>
          {visitId && query.data && <LabProgressPill orders={query.data} />}
        </div>
        <div className="flex items-center gap-2">
        {drawsTubes && visitId && (
          <CollectSamplesDialog visitId={visitId} canReject={canAccess(user?.role, LAB_ROLES)} />
        )}
        {visitId && canCollect && (
          <Button size="sm" variant="outline" disabled={readOnly} asChild={!readOnly}>
            {readOnly ? (
              <span><FlaskConical /> Order lab tests</span>
            ) : (
              <Link to={`/labs/order?visitId=${visitId}`}>
                <FlaskConical /> Order lab tests
              </Link>
            )}
          </Button>
        )}
        {visitId && !canCollect && <NewLabOrderDialog visitId={visitId} readOnly={readOnly} />}
        </div>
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

/** "Lab: 2/5 done" — cancelled orders are left out of the total. No amounts. */
function LabProgressPill({ orders }: { orders: { status: string }[] }) {
  const live = orders.filter((order) => order.status !== "cancelled");
  if (live.length === 0) return null;
  const done = live.filter((order) => order.status === "completed").length;
  return (
    <Badge variant={done === live.length ? "default" : "secondary"} className="tabular">
      Lab: {done}/{live.length} done
    </Badge>
  );
}
