import { Card, CardContent } from "@/shared/components/ui/card";
import type { LabOrderSummary, LabProfile, LabTest } from "../schemas/labSchema";

export function LabsSummaryCards({
  tests,
  profiles,
  orders,
}: {
  tests: LabTest[];
  profiles: LabProfile[];
  orders: LabOrderSummary[];
}) {
  const activeOrders = orders.filter(
    (order) => order.status === "ordered" || order.status === "in_progress",
  );
  const cards = [
    ["Active tests", tests.filter((test) => test.active).length],
    ["Active profiles", profiles.filter((profile) => profile.active).length],
    ["Pending orders", activeOrders.length],
    ["Total orders", orders.length],
  ] as const;

  return (
    <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
      {cards.map(([label, value]) => (
        <Card key={label}>
          <CardContent className="pt-6">
            <p className="text-sm text-muted-foreground">{label}</p>
            <p className="text-2xl font-semibold tabular-nums">{value}</p>
          </CardContent>
        </Card>
      ))}
    </div>
  );
}
