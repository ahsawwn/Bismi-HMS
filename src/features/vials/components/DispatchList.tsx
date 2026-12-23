import { toast } from "sonner";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { formatMoney } from "@/shared/lib/utils";
import type { ExternalDispatch } from "../api/vialApi";
import { useExternalDispatches, useFinishDispatch } from "../hooks/useVials";
import { utcStamp } from "../lib/when";
import { DispatchPaymentDialog } from "./DispatchPaymentDialog";

const STATUS = { dispatched: "On the way", received: "Received", cancelled: "Cancelled" } as const;

/** Dispatches of the last 60 days. The desk books each bill; the lab never sees amounts. */
export function DispatchList({ canPay }: { canPay: boolean }) {
  const dispatches = useExternalDispatches();
  return (
    <Card>
      <CardHeader>
        <CardTitle>Dispatches</CardTitle>
        <CardDescription>Tubes sent to the external lab in the last 60 days.</CardDescription>
      </CardHeader>
      <CardContent className="space-y-3">
        {dispatches.isPending ? (
          <Skeleton className="h-24 w-full" />
        ) : dispatches.isError ? (
          <p className="text-sm text-destructive">{dispatches.error.message}</p>
        ) : dispatches.data.length === 0 ? (
          <p className="text-sm text-muted-foreground">No dispatches yet.</p>
        ) : (
          dispatches.data.map((dispatch) => <DispatchRow key={dispatch.id} dispatch={dispatch} canPay={canPay} />)
        )}
      </CardContent>
    </Card>
  );
}

function DispatchRow({ dispatch, canPay }: { dispatch: ExternalDispatch; canPay: boolean }) {
  const finish = useFinishDispatch();
  const act = (to: "received" | "cancelled") =>
    finish.mutate(
      { id: dispatch.id, to },
      { onSuccess: () => toast.success(`Dispatch #${dispatch.id} ${to}`), onError: (error) => toast.error(error.message) },
    );
  const open = dispatch.status === "dispatched";
  return (
    <div className="space-y-3 rounded-xl border p-4 text-sm">
      <div className="flex flex-wrap items-center gap-2">
        <span className="font-medium">#{dispatch.id} · {dispatch.labName}</span>
        <Badge variant={dispatch.status === "cancelled" ? "outline" : "secondary"}>{STATUS[dispatch.status]}</Badge>
        <span className="text-muted-foreground">
          {utcStamp(dispatch.dispatchedAt)}
          {dispatch.dispatchedByName ? ` by ${dispatch.dispatchedByName}` : ""}
        </span>
        <span className="ml-auto flex flex-wrap items-center gap-2">
          {canPay && dispatch.paid && dispatch.costPaise !== null && (
            <span className="tabular">Paid {formatMoney(dispatch.costPaise)}</span>
          )}
          {!canPay && dispatch.paid && <Badge variant="outline">Bill recorded</Badge>}
          {canPay && !dispatch.paid && dispatch.status !== "cancelled" && <DispatchPaymentDialog dispatch={dispatch} />}
          {open && (
            <Button size="sm" variant="outline" loading={finish.isPending} onClick={() => act("received")}>
              Mark received
            </Button>
          )}
          {open && !dispatch.paid && (
            <Button size="sm" variant="ghost" disabled={finish.isPending} onClick={() => act("cancelled")}>
              Cancel
            </Button>
          )}
        </span>
      </div>
      <ul className="space-y-0.5 text-xs text-muted-foreground">
        {dispatch.vials.map((vial) => (
          <li key={vial.visitVialId}>
            <span className="font-mono">{vial.barcode}</span> · {vial.patientName ?? `Visit #${vial.visitId}`} ·{" "}
            {vial.testNames.join(", ")}
          </li>
        ))}
      </ul>
      {dispatch.notes && <p className="text-xs">{dispatch.notes}</p>}
    </div>
  );
}
