import { useState } from "react";
import { toast } from "sonner";

import { useLabProfiles, useLabTests } from "@/features/labs/hooks/useLabs";
import { useTestSelection, type SelectionValue } from "@/features/labs/components/test-browser/useTestSelection";
import { usePatientRegistration } from "@/features/patients/hooks/usePatientRegistration";
import { usePatientOpenVisit } from "@/features/patients/hooks/usePatients";
import type { CreatePatientInput, Patient } from "@/features/patients/schemas/patientSchema";
import type { PaymentMethod } from "@/features/payments/lib/methods";
import { paiseFromRupees, rupeesFromPaise } from "@/shared/components/ui/money-input";
import { openWalkinReceipt } from "../api/walkinLabApi";
import type { WalkinLabResult } from "../schemas/walkinLabSchema";
import { useCreateWalkinLab } from "./useWalkinLab";

export type WalkinStep = "patient" | "tests" | "payment" | "done";
const EMPTY: SelectionValue = { testIds: [], profileIds: [] };

/** State of the three-step walk-in lab dialog: patient → tests → payment. */
export function useWalkinLabFlow() {
  const [step, setStep] = useState<WalkinStep>("patient");
  const [patient, setPatient] = useState<Patient | null>(null);
  const [newPatient, setNewPatient] = useState<CreatePatientInput | null>(null);
  const [confirmedFor, setConfirmedFor] = useState<number | null>(null);
  const [value, setValue] = useState<SelectionValue>(EMPTY);
  const [rupees, setRupees] = useState<string | null>(null);
  const [method, setMethod] = useState<PaymentMethod>("cash");
  const [reference, setReference] = useState("");
  const [result, setResult] = useState<WalkinLabResult | null>(null);
  const registration = usePatientRegistration();
  const openVisit = usePatientOpenVisit(patient?.id ?? null);
  const tests = useLabTests();
  const profiles = useLabProfiles();
  const selection = useTestSelection(tests.data, profiles.data, value, setValue);
  const create = useCreateWalkinLab();

  const total = selection.totals.totalPaise;
  const amountPaise = rupees === null ? total : paiseFromRupees(rupees);
  const confirmed = patient !== null && confirmedFor === patient.id;
  const creating = !patient && registration.creating;

  async function nextFromPatient() {
    if (patient) {
      if (openVisit.data && !confirmed) return;
      setNewPatient(null);
      setStep("tests");
    } else if (creating && !registration.guard.blocked) {
      await registration.form.handleSubmit((values) => {
        setNewPatient(registration.toInput(values));
        setStep("tests");
      })();
    } else {
      toast.error("Search for a patient or create a new one first");
    }
  }

  function submit() {
    if (amountPaise > total) {
      toast.error("Amount is more than the tests cost");
      return;
    }
    create.mutate(
      {
        patientId: patient?.id ?? null,
        newPatient: patient ? null : newPatient,
        allowSecondVisit: confirmed,
        testIds: value.testIds,
        profileIds: value.profileIds,
        payment: amountPaise > 0
          ? { amountPaise, method, reference: method === "cash" ? null : reference.trim() || null }
          : null,
      },
      {
        onSuccess: (created) => {
          setResult(created);
          setStep("done");
          toast.success(`Walk-in lab registered for ${created.patientName}`);
          // The visit is saved; a PDF problem only means "print again" later.
          openWalkinReceipt(created.visitId).catch((error: unknown) =>
            toast.error(error instanceof Error ? error.message : "Could not open the receipt"),
          );
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  function reset() {
    setStep("patient");
    setPatient(null);
    setNewPatient(null);
    setConfirmedFor(null);
    setValue(EMPTY);
    setRupees(null);
    setMethod("cash");
    setReference("");
    setResult(null);
    registration.reset();
    create.reset();
  }

  return {
    step, setStep, patient, setPatient, registration, openVisit, confirmed, creating,
    confirmSecondVisit: () => patient && setConfirmedFor(patient.id),
    tests, profiles, selection, total,
    amountPaise, amountText: rupees ?? rupeesFromPaise(total), setRupees,
    method, setMethod, reference, setReference,
    create, result, nextFromPatient, submit, reset,
    dirty: step !== "done" && (patient !== null || registration.form.formState.isDirty || selection.count > 0),
  };
}

export type WalkinLabFlow = ReturnType<typeof useWalkinLabFlow>;
