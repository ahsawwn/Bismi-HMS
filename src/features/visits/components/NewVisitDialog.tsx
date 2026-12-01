import { useState } from "react";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { PatientEntryForm } from "@/features/reception/components/PatientEntryForm";
import { TokenSuccess } from "@/features/reception/components/TokenSuccess";
import { printThermalDocument } from "@/features/reception/api/thermalApi";
import type { Patient } from "@/features/patients/schemas/patientSchema";
import type { ReceptionVisitResult } from "@/features/reception/schemas/receptionSchema";
import { usePrintPreferences } from "@/features/settings/hooks/useSettings";
import { useActiveShift } from "@/features/shifts/hooks/useShifts";
import { Button } from "@/shared/components/ui/button";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/shared/components/ui/dialog";

/** Pass `patient` to skip the search, e.g. from the patient page. */
export function NewVisitDialog({ patient }: { patient?: Patient }) {
  const [open, setOpen] = useState(false);
  const [result, setResult] = useState<ReceptionVisitResult | null>(null);
  const [printing, setPrinting] = useState(false);
  const [dirty, setDirty] = useState(false);
  const guard = useGuardedClose(dirty && !result, () => handleOpenChange(false));
  const activeShift = useActiveShift();
  const preferences = usePrintPreferences();

  function handleOpenChange(next: boolean) {
    setOpen(next);
    setDirty(false);
    if (!next) {
      setResult(null);
      setPrinting(false);
    }
  }

  async function printTokenSlip(target?: ReceptionVisitResult) {
    const visitId = (target ?? result)?.visit.id;
    if (visitId === undefined) return;
    setPrinting(true);
    try {
      await printThermalDocument(visitId, "token");
      toast.success("Token slip sent to the printer");
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not open the token slip");
    } finally {
      setPrinting(false);
    }
  }

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        <DialogTrigger asChild>
          <Button size="sm" disabled={!activeShift.data}>
            <Plus /> New visit
          </Button>
        </DialogTrigger>
        <DialogContent
          size={result ? undefined : "form"}
          className={result ? undefined : "sm:top-8 sm:translate-y-0"}
          {...guard.contentProps}
        >
          <DialogHeader>
            <DialogTitle>{result ? "Patient registered" : "New visit"}</DialogTitle>
            <DialogDescription>
              {result
                ? "The visit and token are saved. Open the slip on a printer or continue with the next patient."
                : "Search by CNIC, phone or name. If nobody matches, register them here in the same step."}
            </DialogDescription>
          </DialogHeader>
          {result ? (
            <TokenSuccess
              result={result}
              printing={printing}
              onPrint={() => void printTokenSlip()}
              onNext={() => setResult(null)}
              onClose={() => handleOpenChange(false)}
            />
          ) : (
            <PatientEntryForm
              patient={patient}
              onSuccess={(created) => {
                setResult(created);
                if (preferences.data?.autoTokenSlip) {
                  void printTokenSlip(created);
                }
              }}
              onDirtyChange={setDirty}
              onCancel={guard.requestClose}
              onLeave={() => handleOpenChange(false)}
            />
          )}
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
