import { useState } from "react";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { PatientEntryForm } from "@/features/reception/components/PatientEntryForm";
import { TokenSuccess } from "@/features/reception/components/TokenSuccess";
import { printThermalDocument } from "@/features/reception/api/thermalApi";
import type { ReceptionVisitResult } from "@/features/reception/schemas/receptionSchema";
import { usePrintPreferences } from "@/features/settings/hooks/useSettings";
import { useActiveShift } from "@/features/shifts/hooks/useShifts";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/shared/components/ui/dialog";

export function NewVisitDialog() {
  const [open, setOpen] = useState(false);
  const [result, setResult] = useState<ReceptionVisitResult | null>(null);
  const [printing, setPrinting] = useState(false);
  const activeShift = useActiveShift();
  const preferences = usePrintPreferences();

  function handleOpenChange(next: boolean) {
    setOpen(next);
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
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger asChild>
        <Button size="sm" disabled={!activeShift.data}>
          <Plus /> New visit
        </Button>
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{result ? "Patient registered" : "New visit"}</DialogTitle>
          <DialogDescription>
            {result
              ? "The visit and token are saved. Open the slip on a printer or continue with the next patient."
              : "Search or register a patient, choose an on-duty doctor, and issue the token in one step."}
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
            onSuccess={(created) => {
              setResult(created);
              if (preferences.data?.autoTokenSlip) {
                void printTokenSlip(created);
              }
            }}
            onCancel={() => handleOpenChange(false)}
          />
        )}
      </DialogContent>
    </Dialog>
  );
}
