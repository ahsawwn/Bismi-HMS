import { useState } from "react";
import { Lock, Printer, Unlock } from "lucide-react";
import { toast } from "sonner";

import { ReasonDialog } from "@/features/bloodbank/components/ReasonDialog";
import { Button } from "@/shared/components/ui/button";
import { DialogFooter } from "@/shared/components/ui/dialog";
import { openUltrasoundReport, reopenUltrasound } from "../api/gynecApi";
import { useGynecMutation } from "../hooks/useGynec";
import type { UltrasoundReport } from "../schemas/gynecSchema";

/** Draft: Cancel · Save draft · Sign. Signed: Close · Reopen · Print. */
export function UltrasoundFooter({ report, canWrite, saving, signing, onCancel, onSave, onSign, onReopened }: {
  report?: UltrasoundReport; canWrite: boolean; saving: boolean; signing: boolean;
  onCancel: () => void; onSave: () => void; onSign: () => void; onReopened: (report: UltrasoundReport) => void;
}) {
  const [reopening, setReopening] = useState(false);
  const [printing, setPrinting] = useState(false);
  const reopen = useGynecMutation((reason: string) => reopenUltrasound(report?.id ?? 0, reason));

  async function print() {
    if (!report) return;
    setPrinting(true);
    try {
      await openUltrasoundReport(report.id);
    } catch (error) {
      toast.error((error as Error).message);
    } finally {
      setPrinting(false);
    }
  }

  if (report?.signedAt || !canWrite) {
    return (
      <>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={onCancel}>Close</Button>
          {canWrite && <Button type="button" variant="outline" onClick={() => setReopening(true)}><Unlock /> Reopen</Button>}
          {report && <Button type="button" loading={printing} onClick={() => void print()}><Printer /> Print A4</Button>}
        </DialogFooter>
        {reopening && (
          <ReasonDialog
            title="Reopen signed report"
            description="The report becomes editable and must be signed again. The reason is audited."
            actionLabel="Reopen"
            mutation={reopen}
            onSubmit={async (reason) => onReopened(await reopen.mutateAsync(reason))}
            onClose={() => setReopening(false)}
          />
        )}
      </>
    );
  }
  return (
    <DialogFooter>
      <Button type="button" variant="outline" onClick={onCancel}>Cancel</Button>
      {report && <Button type="button" variant="outline" loading={printing} onClick={() => void print()}><Printer /> Preview</Button>}
      <Button type="button" variant="outline" loading={saving} disabled={signing} onClick={onSave}>Save draft</Button>
      <Button type="button" loading={signing} disabled={saving} onClick={onSign}><Lock /> Sign</Button>
    </DialogFooter>
  );
}
