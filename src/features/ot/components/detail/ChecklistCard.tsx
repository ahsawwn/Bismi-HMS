import { Printer } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { openSafetyChecklist } from "../../api/otPrint";
import { useOtSettings } from "../../hooks/useOt";
import { useOtAccess } from "../../hooks/useOtAccess";
import { PHASES, type SurgeryDetail } from "../../schemas/otSchema";
import { ChecklistPhase } from "./ChecklistPhase";

/** WHO surgical safety checklist. Start needs sign-in + time-out; complete needs sign-out. */
export function ChecklistCard({ detail }: { detail: SurgeryDetail }) {
  const access = useOtAccess();
  const required = useOtSettings().data?.safetyChecklistRequired ?? true;
  const { surgery } = detail;
  const open = !surgery.surgeonSignatureAt && !["cancelled", "completed"].includes(surgery.status);

  return (
    <Card>
      <CardHeader className="flex flex-row items-start justify-between gap-2 space-y-0">
        <div className="space-y-1">
          <CardTitle className="text-base">Surgical safety checklist</CardTitle>
          <CardDescription>
            {required ? "Sign-in and time-out are required before Start Surgery." : "Checklist before start is optional (Settings → OT)."}
            {" "}Sign-out is always required before Complete.
          </CardDescription>
        </div>
        <Button size="sm" variant="outline" onClick={() => void openSafetyChecklist(surgery.id)}><Printer /> Print</Button>
      </CardHeader>
      <CardContent className="space-y-3">
        {PHASES.map((phase) => (
          <ChecklistPhase key={phase} surgeryId={surgery.id} phase={phase} checklist={detail.checklist}
            editable={open && access.canChecklist && (phase !== "signout" || surgery.status === "in_progress")}
            canOverride={access.canOverride} />
        ))}
      </CardContent>
    </Card>
  );
}
