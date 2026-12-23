import { Link, useNavigate } from "react-router-dom";

import { Button } from "@/shared/components/ui/button";
import { useOtAccess } from "../hooks/useOtAccess";
import { useOtSettings } from "../hooks/useOt";
import { useStartSurgery } from "../hooks/useOtMutations";
import { drName, timeRange } from "../lib/ot";
import type { Surgery } from "../schemas/otSchema";
import { SurgeryStatusBadge } from "./SurgeryStatusBadge";

/** One booking on the Today board, with the action its status allows. */
export function SurgeryCard({ surgery }: { surgery: Surgery }) {
  const navigate = useNavigate();
  const access = useOtAccess();
  const required = useOtSettings().data?.safetyChecklistRequired ?? true;
  const start = useStartSurgery();
  const open = () => void navigate(`/ot/surgery/${surgery.id}`);
  const waiting = ["scheduled", "pre_op", "postponed"].includes(surgery.status);
  const checklistReady = !required || (surgery.signinDone && surgery.timeoutDone);

  return (
    <div className="space-y-3 rounded-lg border p-4">
      <div className="flex items-start justify-between gap-2">
        <div className="min-w-0">
          <p className="tabular text-sm text-muted-foreground">{timeRange(surgery)}</p>
          <Link to={`/ot/surgery/${surgery.id}`} className="text-base font-semibold hover:underline">
            {surgery.patientName}{surgery.tokenLabel && <span className="text-muted-foreground"> · {surgery.tokenLabel}</span>}
          </Link>
          <p className="text-sm">{surgery.procedureName}</p>
          <p className="text-sm text-muted-foreground">{drName(surgery.primarySurgeonName)}</p>
        </div>
        <SurgeryStatusBadge surgery={surgery} />
      </div>
      <div className="flex flex-wrap gap-2">
        {waiting && access.canOperate && (checklistReady ? (
          <Button size="sm" loading={start.isPending} onClick={() => start.mutate(surgery.id)}>Start Surgery</Button>
        ) : (
          <Button size="sm" onClick={open}>Open checklist to start</Button>
        ))}
        {surgery.status === "in_progress" && access.canOperate && (
          <Button size="sm" onClick={open}>Complete Surgery</Button>
        )}
        {surgery.status === "completed" && <Button size="sm" variant="outline" onClick={open}>View Record</Button>}
        {waiting && !access.canOperate && <Button size="sm" variant="outline" onClick={open}>Open</Button>}
      </div>
    </div>
  );
}
