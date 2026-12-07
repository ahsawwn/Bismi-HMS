import { useState } from "react";
import { FileText, PenLine, Ticket } from "lucide-react";
import { toast } from "sonner";

import { ReasonDialog } from "@/features/bloodbank/components/ReasonDialog";
import { Button } from "@/shared/components/ui/button";
import { cancelSurgery, reopenSurgery } from "../../api/otApi";
import { openOperativeNotes, printBookingSlip } from "../../api/otPrint";
import { useOtAccess } from "../../hooks/useOtAccess";
import { useOtSettings } from "../../hooks/useOt";
import { useSignSurgery, useStartSurgery, useSurgeryMutation } from "../../hooks/useOtMutations";
import { drName, isEditable } from "../../lib/ot";
import type { Surgery } from "../../schemas/otSchema";
import { ScheduleSurgeryDialog } from "../ScheduleSurgeryDialog";
import { PostponeDialog } from "./PostponeDialog";

type Open = "edit" | "postpone" | "cancel" | "reopen" | null;
const run = (task: () => Promise<void>) => void task().catch((error: Error) => toast.error(error.message));

/** Status actions, documents and the surgeon's attestation. */
export function SurgeryActions({ surgery }: { surgery: Surgery }) {
  const access = useOtAccess();
  const required = useOtSettings().data?.safetyChecklistRequired ?? true;
  const [open, setOpen] = useState<Open>(null);
  const start = useStartSurgery();
  const sign = useSignSurgery();
  const cancel = useSurgeryMutation((reason: string) => cancelSurgery(surgery.id, reason), null);
  const reopen = useSurgeryMutation((reason: string) => reopenSurgery(surgery.id, reason), null);
  const editable = isEditable(surgery);
  const checklistReady = !required || (surgery.signinDone && surgery.timeoutDone);
  const surgeon = access.isSurgeonOf(surgery);

  return (
    <div className="flex flex-wrap gap-2">
      {editable && access.canOperate && (
        <Button loading={start.isPending} disabled={!checklistReady} onClick={() => start.mutate(surgery.id)}
          title={checklistReady ? undefined : "Complete the sign-in and time-out phases first"}>
          Start Surgery
        </Button>
      )}
      {surgery.status === "completed" && !surgery.surgeonSignatureAt && surgeon && (
        <Button loading={sign.isPending} onClick={() => sign.mutate(surgery.id)}><PenLine /> Sign and lock</Button>
      )}
      {surgery.status === "completed" && !surgery.surgeonSignatureAt && !surgeon && (
        <span className="self-center text-sm text-muted-foreground">Not signed — only {drName(surgery.primarySurgeonName)} can sign.</span>
      )}
      {surgery.surgeonSignatureAt && (surgeon || access.isAdmin) && (
        <Button variant="outline" onClick={() => setOpen("reopen")}>Reopen for correction</Button>
      )}
      <Button variant="outline" onClick={() => run(() => openOperativeNotes(surgery.id))}><FileText /> Print Operative Notes</Button>
      {surgery.status !== "cancelled" && (
        <Button variant="outline" onClick={() => run(() => printBookingSlip(surgery.id))}><Ticket /> Booking slip</Button>
      )}
      {editable && access.canSchedule && (
        <>
          <Button variant="outline" onClick={() => setOpen("edit")}>Edit</Button>
          <Button variant="outline" onClick={() => setOpen("postpone")}>Postpone</Button>
          <Button variant="outline" className="text-destructive" onClick={() => setOpen("cancel")}>Cancel surgery</Button>
        </>
      )}
      {open === "edit" && <ScheduleSurgeryDialog surgery={surgery} onClose={() => setOpen(null)} />}
      {open === "postpone" && <PostponeDialog surgery={surgery} onClose={() => setOpen(null)} />}
      {open === "cancel" && (
        <ReasonDialog title="Cancel surgery" actionLabel="Cancel surgery" mutation={cancel}
          description="Unpaid charges are voided and linked blood requests released. Paid charges stay for a refund at the desk."
          onSubmit={(reason) => cancel.mutateAsync(reason)} onClose={() => setOpen(null)} />
      )}
      {open === "reopen" && (
        <ReasonDialog title="Reopen signed record" actionLabel="Reopen" mutation={reopen}
          description="The record unlocks for correction and must be signed again. The reason is kept in the audit log."
          onSubmit={(reason) => reopen.mutateAsync(reason)} onClose={() => setOpen(null)} />
      )}
    </div>
  );
}
