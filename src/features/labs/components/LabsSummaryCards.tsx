import { Card, CardContent } from "@/shared/components/ui/card";
import type { LabOrderSummary } from "../schemas/labSchema";

export function LabsSummaryCards({ orders }: { orders: LabOrderSummary[] }) {
  const pending = orders.filter(
    (order) => order.status === "ordered" || order.status === "in_progress",
  ).length;
  const cards = [
    ["Pending orders", pending],
    ["Total orders", orders.length],
  ] as const;

  return (
    <div className="grid gap-4 sm:grid-cols-2">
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
