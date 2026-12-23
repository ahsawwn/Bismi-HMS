import { useState } from "react";
import { Search } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import type { LabOrderSummary } from "../schemas/labSchema";
import { LabQueueCard } from "./LabQueueCard";

const PAGE = 10;
const GROUPS = [
  { status: "ordered", title: "Pending", dot: "bg-amber-500" },
  { status: "in_progress", title: "In progress", dot: "bg-sky-500" },
  { status: "completed", title: "Completed", dot: "bg-emerald-500" },
  { status: "cancelled", title: "Cancelled", dot: "bg-muted-foreground" },
] as const;

interface LabQueueBoardProps {
  orders: LabOrderSummary[];
  isLoading: boolean;
  canShare: boolean;
  onOpen: (id: number) => void;
}

/** Orders grouped by status. Cancelled orders appear only when there are some. */
export function LabQueueBoard({ orders, isLoading, canShare, onOpen }: LabQueueBoardProps) {
  const [query, setQuery] = useState("");
  const needle = query.trim().toLowerCase();
  const matching = orders.filter((order) =>
    [order.patientName, order.patientCnic, `#${order.id}`].some((text) => text?.toLowerCase().includes(needle)),
  );

  return (
    <div className="space-y-4">
      <div className="relative sm:w-80">
        <Search className="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
        <Input
          aria-label="Search orders"
          placeholder="Search patient, CNIC or order…"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          className="pl-10"
        />
      </div>
      <div className="grid items-start gap-4 lg:grid-cols-3">
        {GROUPS.map((group) => {
          const rows = matching.filter((order) => order.status === group.status);
          if (group.status === "cancelled" && rows.length === 0) return null;
          return (
            <section key={group.status} aria-label={group.title} className="space-y-3 rounded-xl border border-border/60 bg-card p-4 shadow-card">
              <h2 className="flex items-center gap-2 px-1 text-base font-semibold">
                <span className={cn("size-2 rounded-full", group.dot)} aria-hidden="true" />
                {group.title}
                <span className="tabular ml-auto text-sm font-normal text-muted-foreground">{rows.length}</span>
              </h2>
              {isLoading ? (
                <Skeleton className="h-28 w-full rounded-lg" />
              ) : (
                <OrderList key={needle} rows={rows} canShare={canShare} onOpen={onOpen} />
              )}
            </section>
          );
        })}
      </div>
    </div>
  );
}

function OrderList({ rows, canShare, onOpen }: { rows: LabOrderSummary[]; canShare: boolean; onOpen: (id: number) => void }) {
  const [shown, setShown] = useState(PAGE);
  if (rows.length === 0) {
    return <p className="rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground">No orders here.</p>;
  }
  return (
    <>
      {rows.slice(0, shown).map((order) => (
        <LabQueueCard key={order.id} order={order} canShare={canShare} onOpen={() => onOpen(order.id)} />
      ))}
      {rows.length > shown && (
        <Button variant="ghost" size="sm" className="w-full" onClick={() => setShown(shown + PAGE)}>
          Show more ({rows.length - shown})
        </Button>
      )}
    </>
  );
}
