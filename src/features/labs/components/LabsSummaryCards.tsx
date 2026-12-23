import { CheckCircle2, ClipboardList, FlaskConical, Hourglass } from "lucide-react";

import { StatCard } from "@/shared/components/layout/StatCard";
import type { LabOrderSummary } from "../schemas/labSchema";

export function LabsSummaryCards({ orders, loading }: { orders: LabOrderSummary[]; loading: boolean }) {
  const count = (status: LabOrderSummary["status"]) =>
    orders.filter((order) => order.status === status).length;

  return (
    <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
      <StatCard icon={Hourglass} label="Pending" loading={loading} value={count("ordered")} />
      <StatCard icon={FlaskConical} label="In progress" loading={loading} value={count("in_progress")} />
      <StatCard icon={CheckCircle2} label="Completed" loading={loading} value={count("completed")} />
      <StatCard icon={ClipboardList} label="Total orders" loading={loading} value={orders.length} />
    </div>
  );
}
