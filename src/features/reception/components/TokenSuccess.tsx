import { CheckCircle2, Printer, UserPlus } from "lucide-react";

import type { ReceptionVisitResult } from "@/features/reception/schemas/receptionSchema";
import { Button } from "@/shared/components/ui/button";
import { DialogBody, DialogFooter } from "@/shared/components/ui/dialog";

interface TokenSuccessProps {
  result: ReceptionVisitResult;
  printing: boolean;
  onPrint: () => void;
  onNext: () => void;
  onClose: () => void;
}

export function TokenSuccess({ result, printing, onPrint, onNext, onClose }: TokenSuccessProps) {
  return (
    <>
      <DialogBody className="space-y-5 text-center">
        <CheckCircle2 className="mx-auto size-12 text-emerald-600" aria-hidden="true" />
        <div className="space-y-1">
          <p className="text-sm font-medium text-muted-foreground">Token issued</p>
          <p className="text-5xl font-semibold tracking-tight tabular">{result.token.tokenLabel}</p>
        </div>
        <div className="rounded-lg border bg-muted/40 p-4 text-left text-sm">
          <p className="font-medium">{result.visit.patientName}</p>
          <p className="text-muted-foreground">{result.token.doctorName}</p>
          <p className="mt-2 text-xs text-muted-foreground">Visit #{result.visit.id}</p>
        </div>
      </DialogBody>
      <DialogFooter>
        <Button variant="outline" onClick={onPrint} loading={printing} disabled={printing}>
          <Printer /> Print slip
        </Button>
        <Button variant="outline" onClick={onNext}>
          <UserPlus /> Next patient
        </Button>
        <Button onClick={onClose}>Done</Button>
      </DialogFooter>
    </>
  );
}
