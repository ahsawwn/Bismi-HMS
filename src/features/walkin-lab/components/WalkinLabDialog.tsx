import { useState } from "react";
import { FlaskConical } from "lucide-react";

import { useActiveShift } from "@/features/shifts/hooks/useShifts";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useWalkinLabFlow, type WalkinStep } from "../hooks/useWalkinLabFlow";
import { WalkinPatientStep } from "./WalkinPatientStep";
import { WalkinPaymentStep } from "./WalkinPaymentStep";
import { WalkinSuccess } from "./WalkinSuccess";
import { WalkinTestsStep } from "./WalkinTestsStep";

const STEPS: Record<Exclude<WalkinStep, "done">, { n: number; title: string; hint: string }> = {
  patient: { n: 1, title: "Patient", hint: "Search by CNIC, phone or name, or register a new patient." },
  tests: { n: 2, title: "Tests", hint: "Add tests or profiles from the slip. Prices are the catalogue's." },
  payment: { n: 3, title: "Payment", hint: "Collect now; the 80mm receipt opens with the reporting time." },
};

/** Lab-only walk-in from the desk: no doctor, no token, receipt with reporting time. */
export function WalkinLabDialog() {
  const [open, setOpen] = useState(false);
  const flow = useWalkinLabFlow();
  const activeShift = useActiveShift();
  const close = () => {
    setOpen(false);
    flow.reset();
  };
  const guard = useGuardedClose(flow.dirty, close);
  const meta = flow.step === "done" ? null : STEPS[flow.step];
  const busy = flow.create.isPending;
  const canNext =
    flow.step === "patient"
      ? (flow.patient !== null && (!flow.openVisit.data || flow.confirmed)) ||
        (flow.creating && !flow.registration.guard.blocked)
      : flow.step === "tests"
        ? flow.selection.count > 0
        : flow.amountPaise <= flow.total;

  function next() {
    if (flow.step === "patient") void flow.nextFromPatient();
    else if (flow.step === "tests") flow.setStep("payment");
    else flow.submit();
  }

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? setOpen(true) : guard.requestClose())}>
        <DialogTrigger asChild>
          <Button size="sm" variant="outline" disabled={!activeShift.data}>
            <FlaskConical /> Walk-in Lab Patient
          </Button>
        </DialogTrigger>
        <DialogContent className="sm:top-8 sm:translate-y-0" preventClose={busy} {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>
              {meta ? `Walk-in lab · ${meta.n}/3 ${meta.title}` : "Walk-in lab registered"}
            </DialogTitle>
            <DialogDescription>
              {meta?.hint ?? "Visit, tests and payment are saved. The receipt shows when results are ready."}
            </DialogDescription>
          </DialogHeader>
          {flow.step === "done" && flow.result ? (
            <WalkinSuccess result={flow.result} onNext={flow.reset} onClose={close} />
          ) : (
            <>
              <DialogBody>
                <FormErrorBanner mutation={flow.create} />
                {flow.step === "patient" && <WalkinPatientStep flow={flow} onLeave={close} />}
                {flow.step === "tests" && <WalkinTestsStep flow={flow} />}
                {flow.step === "payment" && <WalkinPaymentStep flow={flow} />}
              </DialogBody>
              <DialogFooter>
                {flow.step === "patient" ? (
                  <Button variant="outline" onClick={guard.requestClose}>Cancel</Button>
                ) : (
                  <Button
                    variant="outline"
                    disabled={busy}
                    onClick={() => flow.setStep(flow.step === "payment" ? "tests" : "patient")}
                  >
                    Back
                  </Button>
                )}
                <Button onClick={next} disabled={!canNext || busy} loading={busy}>
                  {flow.step === "payment" ? "Confirm & print receipt" : "Next"}
                </Button>
              </DialogFooter>
            </>
          )}
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
