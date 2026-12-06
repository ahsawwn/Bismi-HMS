import { useState } from "react";

import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { useBloodAccess } from "../hooks/useBloodAccess";
import { componentLabel, label, localStamp, REACTION_LABEL, statusKind, urgencyKind } from "../lib/bloodbank";
import type { Transfusion, VisitBlood } from "../schemas/bloodbankSchema";
import { TransfusionDetailDialog } from "./TransfusionDetailDialog";

/** Requests with their cross-matched units and transfusions (visit card, patient tab). */
export function BloodHistory({ blood }: { blood: VisitBlood }) {
  const access = useBloodAccess();
  const [open, setOpen] = useState<Transfusion | null>(null);
  if (blood.requests.length === 0) return <p className="text-sm text-muted-foreground">No blood requested.</p>;

  return (
    <div className="space-y-3">
      {blood.requests.map((request) => {
        const units = blood.crossMatches.filter((row) => row.bloodRequestId === request.id);
        const given = blood.transfusions.filter((row) => row.bloodRequestId === request.id);
        return (
          <div key={request.id} className="rounded-md border p-3 text-sm">
            <div className="flex flex-wrap items-center gap-2">
              <span className="font-medium">{request.unitsRequested} × {componentLabel(request.component)}</span>
              <StatusBadge status={urgencyKind(request.urgency)} label={request.urgency} />
              <StatusBadge status={statusKind(request.status)} label={label(request.status)} />
              <span className="text-xs text-muted-foreground">
                {localStamp(request.requestedAt)} · {request.requestedByName}{request.indication && ` · ${request.indication}`}
              </span>
            </div>
            {units.length > 0 && (
              <ul className="mt-2 space-y-1 text-xs">
                {units.map((row) => (
                  <li key={row.id} className="flex flex-wrap gap-x-3">
                    <span>Bag {row.bagNumber} · {row.unitBloodGroup}</span>
                    <span className="tabular">exp {formatDisplayDate(row.expiryOn)}</span>
                    <span>{row.compatibility}</span>
                    <span>{row.verifiedByName ? `verified by ${row.verifiedByName}` : row.releasedAt ? "released" : "not verified"}</span>
                    <span className="capitalize">{label(row.unitStatus)}</span>
                  </li>
                ))}
              </ul>
            )}
            {given.map((row) => (
              <button key={row.id} type="button" disabled={!access.canView} onClick={() => setOpen(row)}
                className="mt-2 block w-full rounded bg-muted/50 px-2 py-1 text-left text-xs enabled:hover:bg-muted">
                Transfused bag {row.bagNumber}: {localStamp(row.startedAt)} → {row.endedAt ? localStamp(row.endedAt) : "running"}
                {row.reaction && <span className="ml-2 font-medium text-destructive">Reaction: {REACTION_LABEL[row.reaction] ?? row.reaction}</span>}
              </button>
            ))}
          </div>
        );
      })}
      {open && <TransfusionDetailDialog transfusion={open} onClose={() => setOpen(null)} />}
    </div>
  );
}
