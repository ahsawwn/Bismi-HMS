import type { ReactNode } from "react";
import { format, parseISO } from "date-fns";
import { Link } from "react-router-dom";

import { usePatientLabOrders } from "@/features/labs/hooks/useLabs";
import { usePatientPrescriptions } from "@/features/prescriptions/hooks/usePrescriptions";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { formatMoney } from "@/shared/lib/utils";
import type { PatientHistory } from "../../schemas/patientHistorySchema";
import { day, medicinesLine } from "./columns";

const RECENT = 3;

/** The latest of everything, so most questions need no second click. */
export function OverviewTab({
  patientId,
  history,
  onOpenTab,
}: {
  patientId: number;
  history: PatientHistory;
  onOpenTab: (tab: string) => void;
}) {
  const prescriptions = usePatientPrescriptions(patientId);
  const labs = usePatientLabOrders(patientId);
  const outstanding = history.outstanding ?? [];

  return (
    <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
      <Section title="Recent visits" empty="No visits yet." onAll={() => onOpenTab("visits")}>
        {history.visits.slice(0, RECENT).map((visit) => (
          <Link key={visit.id} to={`/visits/${visit.id}`} className="block rounded-md border p-3 hover:bg-accent">
            <Line
              left={[format(parseISO(visit.businessDate), "dd MMM yyyy"), visit.tokenLabel, visit.doctorName].filter(Boolean).join(" · ")}
              right={<Badge variant="outline" className="capitalize">{visit.status}</Badge>}
            />
            <p className="truncate text-xs text-muted-foreground">
              {visit.chiefComplaint ?? "No complaint recorded"}
            </p>
          </Link>
        ))}
      </Section>
      <Section
        title="Recent prescriptions"
        empty="No prescriptions yet."
        error={prescriptions.error?.message}
        onAll={() => onOpenTab("prescriptions")}
      >
        {prescriptions.data?.slice(0, RECENT).map((prescription) => (
          <div key={prescription.id} className="rounded-md border p-3">
            <Line
              left={[day(prescription.createdAt), prescription.doctorName].filter(Boolean).join(" · ")}
              right={<span className="text-xs text-muted-foreground">{prescription.diagnosis}</span>}
            />
            <p className="truncate text-xs text-muted-foreground">{medicinesLine(prescription)}</p>
          </div>
        ))}
      </Section>
      <Section
        title="Recent lab orders"
        empty="No lab orders yet."
        error={labs.error?.message}
        onAll={() => onOpenTab("labs")}
      >
        {labs.data?.slice(0, RECENT).map((order) => (
          <div key={order.id} className="rounded-md border p-3">
            <Line
              left={day(order.orderedAt)}
              right={<Badge variant="outline" className="capitalize">{order.status.replace("_", " ")}</Badge>}
            />
            <p className="truncate text-xs text-muted-foreground">
              {order.items.map((item) => item.testName).join(", ")}
            </p>
          </div>
        ))}
      </Section>
      {outstanding.length > 0 && (
        <Section title="Outstanding charges" empty="" onAll={() => onOpenTab("billing")}>
          {outstanding.slice(0, RECENT).map((charge) => (
            <div key={charge.id} className="rounded-md border p-3">
              <Line
                left={charge.description}
                right={<span className="tabular text-destructive">{formatMoney(charge.balancePaise)}</span>}
              />
              <p className="text-xs text-muted-foreground">Visit #{charge.visitId}</p>
            </div>
          ))}
        </Section>
      )}
    </div>
  );
}

function Section({
  title,
  empty,
  error,
  onAll,
  children,
}: {
  title: string;
  empty: string;
  error?: string;
  onAll: () => void;
  children: ReactNode[] | undefined;
}) {
  return (
    <Card>
      <CardHeader>
        <div className="flex items-center justify-between gap-2">
          <CardTitle className="text-base">{title}</CardTitle>
          <Button size="sm" variant="link" className="h-auto p-0" onClick={onAll}>
            View all
          </Button>
        </div>
      </CardHeader>
      <CardContent className="space-y-2">
        {error ? (
          <p className="text-sm text-destructive">{error}</p>
        ) : children?.length ? (
          children
        ) : (
          <p className="text-sm text-muted-foreground">{children ? empty : "Loading…"}</p>
        )}
      </CardContent>
    </Card>
  );
}

function Line({ left, right }: { left: string; right: ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-2 text-sm">
      <span className="min-w-0 truncate font-medium">{left}</span>
      {right}
    </div>
  );
}
