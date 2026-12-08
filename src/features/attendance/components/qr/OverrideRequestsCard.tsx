import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { formatMoney } from "@/shared/lib/utils";
import { useDecideOverride, useOverrideRequests } from "../../hooks/useQrAttendance";
import { formatClock } from "../../lib/time";
import { ACTION_LABELS, type OverrideRequest } from "../../schemas/qrAttendanceSchema";

/**
 * Admin: "N pending override requests". Approving runs the action for the
 * requester (method `admin_override`, audited); rejecting tells them why.
 * Renders nothing while none are pending.
 */
export function OverrideRequestsCard() {
  const pending = useOverrideRequests(true);
  if (!pending.data || pending.data.length === 0) return null;
  const count = pending.data.length;
  return (
    <Card>
      <CardHeader>
        <CardTitle>
          {count} pending override {count === 1 ? "request" : "requests"}
        </CardTitle>
        <CardDescription>Staff who could not use the attendance QR ask you to record it.</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col divide-y">
        {pending.data.map((request) => (
          <OverrideRow key={request.id} request={request} />
        ))}
      </CardContent>
    </Card>
  );
}

function OverrideRow({ request }: { request: OverrideRequest }) {
  const decide = useDecideOverride();
  const [note, setNote] = useState("");
  const send = (approve: boolean) =>
    decide.mutate(
      { id: request.id, approve, note: note.trim() || null },
      {
        onSuccess: () => toast.success(approve ? `${ACTION_LABELS[request.action]} recorded` : "Request rejected"),
        onError: (error) => toast.error(error.message),
      },
    );
  return (
    <div className="flex flex-wrap items-center gap-3 py-3 first:pt-0 last:pb-0">
      <div className="min-w-48 flex-1 text-sm">
        <p>
          <span className="font-medium">{request.fullName}</span> — {ACTION_LABELS[request.action]}
          {request.closingCashPaise !== null && (
            <span className="tabular text-muted-foreground"> · counted {formatMoney(request.closingCashPaise)}</span>
          )}
        </p>
        <p className="text-muted-foreground">
          <span className="tabular">{formatClock(request.requestedAt)}</span>
          {request.reason && ` · ${request.reason}`}
        </p>
      </div>
      <Input
        className="h-9 w-48"
        placeholder="Note (optional)"
        aria-label={`Note for ${request.fullName}`}
        value={note}
        onChange={(event) => setNote(event.target.value)}
      />
      <Button size="sm" variant="outline" disabled={decide.isPending} onClick={() => send(false)}>
        Reject
      </Button>
      <Button size="sm" loading={decide.isPending} onClick={() => send(true)}>
        Approve
      </Button>
    </div>
  );
}
