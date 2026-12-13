import { Droplets } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useIvSlip, useVisitIvRecordings } from "../hooks/useIv";
import { ivItemLines } from "../lib/ivSlipInput";
import type { IvRecording } from "../schemas/ivSchema";
import { PrintIvSlipButton } from "./PrintIvSlipButton";

/**
 * IV orders on a visit, shown the way the pharmacy slip prints them. All orders
 * go on one combined 80mm slip; the desk prints it here.
 */
export function IvOrdersCard({ visitId, canPrint }: { visitId: number; canPrint: boolean }) {
  const orders = useVisitIvRecordings(visitId);
  const count = orders.data?.length ?? 0;
  const slip = useIvSlip(visitId, canPrint && count > 0);

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-2">
          <Droplets className="h-5 w-5 text-muted-foreground" />
          <h3 className="text-sm font-medium">IV orders</h3>
          {slip.data && (
            <Badge variant="outline" className="font-mono tabular" title="Printed on the pharmacy slip">
              Slip code {slip.data.verificationCode}
            </Badge>
          )}
        </div>
        {canPrint && count > 0 && <PrintIvSlipButton visitId={visitId} count={count} />}
      </div>
      {slip.data && <IvStatusLine orders={orders.data ?? []} />}
      {orders.isPending ? (
        <Skeleton className="h-16 w-full" />
      ) : orders.isError ? (
        <p className="text-sm text-destructive">{orders.error.message}</p>
      ) : count === 0 ? (
        <p className="py-4 text-center text-sm text-muted-foreground">No IV orders on this visit.</p>
      ) : slip.data ? (
        <ul className="space-y-3">
          {slip.data.items.map((item, index) => {
            const [fluid, ...rest] = ivItemLines(item);
            return (
              <li key={index} className="rounded-md border p-3 text-sm">
                <p className="font-medium">{fluid.replace(/^Fluid: /, "")}</p>
                {rest.map((line) => (
                  <p key={line} className="text-muted-foreground">{line.trim()}</p>
                ))}
              </li>
            );
          })}
        </ul>
      ) : (
        <ul className="space-y-2">
          {orders.data.map((order) => (
            <li key={order.id} className="rounded-md border p-3 text-sm">
              <div className="flex items-start justify-between gap-2">
                <p className="font-medium">{order.medicineName}</p>
                <div className="flex items-center gap-1.5">
                  {order.pausedAt && (
                    <Badge variant="outline" className="text-amber-600">
                      Paused
                    </Badge>
                  )}
                  {order.status !== "ordered" && (
                    <Badge variant={order.status === "running" ? "default" : "outline"} className="capitalize">
                      {order.status}
                    </Badge>
                  )}
                </div>
              </div>
              <p className="text-muted-foreground">
                {[
                  order.volumeMl ? `${order.volumeMl}ml` : order.dosage,
                  order.rateMlHr ? `${order.rateMlHr} ml/hr` : order.frequency,
                  order.additives.map((item) => [item.name, item.dose].filter(Boolean).join(" ")).join(", ") || null,
                  order.reason,
                ]
                  .filter(Boolean)
                  .join(" · ") || "—"}
              </p>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

/** Ward progress set by the nurse's phone, e.g. "1 running · 2 completed". */
function IvStatusLine({ orders }: { orders: IvRecording[] }) {
  const running = orders.filter((order) => order.status === "running").length;
  const completed = orders.filter((order) => order.status === "completed").length;
  if (running + completed === 0) return null;
  const parts = [running && `${running} running`, completed && `${completed} completed`].filter(Boolean);
  return <p className="text-sm text-muted-foreground">Ward: {parts.join(" · ")}</p>;
}
