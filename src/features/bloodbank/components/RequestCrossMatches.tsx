import { useState } from "react";

import { Button } from "@/shared/components/ui/button";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { useBloodAccess } from "../hooks/useBloodAccess";
import { useBloodSettings, useRequestCrossMatches } from "../hooks/useBloodBank";
import { componentLabel, label, localStamp, METHOD_LABEL, statusKind } from "../lib/bloodbank";
import type { BloodRequest, CrossMatch } from "../schemas/bloodbankSchema";
import { VerifyCrossmatchDialog } from "./VerifyCrossmatchDialog";

/** Expanded request row: every unit tried, with its result and verification. */
export function RequestCrossMatches({ request }: { request: BloodRequest }) {
  const rows = useRequestCrossMatches(request.id);
  const settings = useBloodSettings();
  const access = useBloodAccess();
  const [verifying, setVerifying] = useState<CrossMatch | null>(null);

  if (rows.isPending) return <Skeleton className="h-16 w-full" />;
  if (rows.isError) return <p className="text-sm text-destructive">{rows.error.message}</p>;
  if (rows.data.length === 0) {
    return <p className="py-2 text-sm text-muted-foreground">No unit cross-matched yet.{request.notes && ` Notes: ${request.notes}`}</p>;
  }
  const needsVerify = settings.data?.requireSecondVerification !== false;

  return (
    <div className="space-y-2 py-2">
      {request.closeReason && <p className="text-sm text-muted-foreground">Closed: {request.closeReason}</p>}
      <ul className="divide-y rounded-md border text-sm">
        {rows.data.map((row) => {
          const canVerify = access.canLab && needsVerify && !row.verifiedAt && !row.releasedAt
            && row.compatibility === "compatible" && row.unitStatus === "crossmatched"
            && row.crossMatchedBy !== access.userId;
          return (
            <li key={row.id} className="flex flex-wrap items-center gap-x-4 gap-y-1 px-3 py-2">
              <span className="font-medium">Bag {row.bagNumber}</span>
              <span>{row.unitBloodGroup} {componentLabel(row.component)}</span>
              <span className="tabular text-muted-foreground">exp {formatDisplayDate(row.expiryOn)}</span>
              <StatusBadge status={row.compatibility === "compatible" ? "active" : "overdue"} label={row.compatibility} />
              <StatusBadge status={statusKind(row.unitStatus)} label={label(row.unitStatus)} />
              <span className="text-xs text-muted-foreground">
                {row.method ? METHOD_LABEL[row.method] : ""} · by {row.crossMatchedByName} {localStamp(row.crossMatchedAt)}
              </span>
              <span className="text-xs">
                {row.verifiedByName ? `Verified by ${row.verifiedByName} ${localStamp(row.verifiedAt)}` : row.releasedAt ? "Released" : "Not verified"}
              </span>
              {canVerify && (
                <Button size="sm" variant="outline" className="ml-auto" onClick={() => setVerifying(row)}>Verify</Button>
              )}
            </li>
          );
        })}
      </ul>
      {verifying && <VerifyCrossmatchDialog crossMatch={verifying} request={request} onClose={() => setVerifying(null)} />}
    </div>
  );
}
