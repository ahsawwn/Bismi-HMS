import { format } from "date-fns";

import type { Role } from "@/features/auth/schemas/authSchema";
import type { VisitToken } from "../schemas/queueSchema";
import type { QueueMutationAction } from "../hooks/useQueueActions";
import { QueueStatusBadge } from "./QueueStatusBadge";
import { QueueTokenMenu } from "./QueueTokenMenu";

interface QueueTokenTileProps {
  token: VisitToken;
  role: Role | undefined;
  busy: boolean;
  prominent?: boolean;
  onAction: (action: QueueMutationAction, token: VisitToken) => void;
}

export function QueueTokenTile({
  token,
  role,
  busy,
  prominent = false,
  onAction,
}: QueueTokenTileProps) {
  return (
    <QueueTokenMenu token={token} role={role} busy={busy} onAction={onAction}>
      <div
        className={
          prominent
            ? "rounded-lg border border-primary/40 bg-primary/5 p-3"
            : "rounded-md border bg-card p-2.5"
        }
      >
        <div className="flex items-start justify-between gap-2">
          <span className="font-semibold tabular-nums">{token.tokenLabel}</span>
          <QueueStatusBadge status={token.status} />
        </div>
        <p className="mt-1 truncate text-sm font-medium">{token.patientName}</p>
        <p className="text-xs text-muted-foreground">
          {token.calledAt ? `Called ${format(new Date(token.calledAt), "h:mm a")}` : "Waiting"}
        </p>
        <p className="mt-1 text-[10px] text-muted-foreground">Right-click for actions</p>
      </div>
    </QueueTokenMenu>
  );
}
