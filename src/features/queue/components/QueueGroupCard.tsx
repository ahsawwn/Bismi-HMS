import type { ReactNode } from "react";

import type { Role } from "@/features/auth/schemas/authSchema";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import type { QueueGroup } from "../schemas/queueSchema";
import type { QueueMutationAction } from "../hooks/useQueueActions";
import { QueueTokenTile } from "./QueueTokenTile";

interface QueueGroupCardProps {
  group: QueueGroup;
  role: Role | undefined;
  busyId: number | null;
  onAction: (action: QueueMutationAction, token: QueueGroup["waiting"][number]) => void;
}

function Lane({
  title,
  empty,
  children,
}: {
  title: string;
  empty: string;
  children: ReactNode;
}) {
  return (
    <div className="space-y-2">
      <p className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">{title}</p>
      {children ?? <p className="text-xs text-muted-foreground">{empty}</p>}
    </div>
  );
}

export function QueueGroupCard({ group, role, busyId, onAction }: QueueGroupCardProps) {
  const total = group.waiting.length + Number(group.inConsult !== null) + group.skipped.length;
  return (
    <Card>
      <CardHeader className="pb-3">
        <CardTitle className="flex items-baseline justify-between gap-2 text-base">
          <span>{group.doctorName}</span>
          <span className="text-xs font-normal text-muted-foreground tabular-nums">
            {total} active
          </span>
        </CardTitle>
        {group.specialty && (
          <p className="text-xs text-muted-foreground">{group.specialty}</p>
        )}
      </CardHeader>
      <CardContent className="space-y-4">
        <Lane title="In consultation" empty="No patient called">
          {group.inConsult && (
            <QueueTokenTile
              token={group.inConsult}
              role={role}
              busy={busyId === group.inConsult.id}
              prominent
              onAction={onAction}
            />
          )}
        </Lane>
        <Lane title="Waiting" empty="No waiting patients">
          <div className="grid gap-2 sm:grid-cols-2">
            {group.waiting.map((token) => (
              <QueueTokenTile
                key={token.id}
                token={token}
                role={role}
                busy={busyId === token.id}
                onAction={onAction}
              />
            ))}
          </div>
        </Lane>
        {group.skipped.length > 0 && (
          <Lane title="Skipped" empty="">
            <div className="grid gap-2 sm:grid-cols-2">
              {group.skipped.map((token) => (
                <QueueTokenTile
                  key={token.id}
                  token={token}
                  role={role}
                  busy={busyId === token.id}
                  onAction={onAction}
                />
              ))}
            </div>
          </Lane>
        )}
        {group.recentlyDone.length > 0 && (
          <div className="border-t pt-3">
            <p className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
              Recently done
            </p>
            <p className="mt-1 text-sm text-muted-foreground tabular-nums">
              {group.recentlyDone.map((token) => token.tokenLabel).join(" · ")}
            </p>
          </div>
        )}
      </CardContent>
    </Card>
  );
}
