import { useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { isCollectable } from "@/features/patient-billing/lib/billing";
import { listPatientCharges } from "@/features/patient-billing/api/patientBillingApi";
import type { BillingCharge } from "@/features/patient-billing/schemas/patientBillingSchema";
import { createVisit } from "@/features/visits/api/visitApi";
import { useCurrentShift } from "@/features/shifts/hooks/useShifts";
import { useCreateLabOrder, useLabProfiles, useLabTests } from "../../hooks/useLabs";
import { useTestSelection, type SelectionValue } from "../test-browser/useTestSelection";

const EMPTY: SelectionValue = { testIds: [], profileIds: [] };

export interface PendingCollect {
  patientId: number;
  charges: BillingCharge[];
}

/** State and actions of the Order Lab Tests screen. */
export function useOrderLabTests(visitId: number | null, patientId: number | null, onVisit: (id: number) => void) {
  const queryClient = useQueryClient();
  const tests = useLabTests();
  const profiles = useLabProfiles();
  const shift = useCurrentShift();
  const create = useCreateLabOrder();
  const [value, setValue] = useState<SelectionValue>(EMPTY);
  const [notes, setNotes] = useState("");
  const [collect, setCollect] = useState<PendingCollect | null>(null);
  const selection = useTestSelection(tests.data, profiles.data, value, setValue);

  const walkIn = useMutation({
    mutationFn: (id: number) =>
      createVisit({ shiftId: shift.data?.id ?? 1, patientId: id, doctorId: null, notes: "Walk-in lab" }),
    onSuccess: (visit) => {
      toast.success("Walk-in lab visit created");
      void queryClient.invalidateQueries({ queryKey: ["patients"] });
      void queryClient.invalidateQueries({ queryKey: ["visits"] });
      onVisit(visit.id);
    },
    onError: (error) => toast.error(error.message),
  });

  async function chargesToCollect(visit: number, patient: number) {
    const charges = await queryClient.fetchQuery({
      queryKey: ["patient-billing", patient, "order-collect", visit],
      queryFn: () =>
        listPatientCharges(patient, { status: "unpaid", from: null, to: null, includeVoided: false }),
      staleTime: 0,
    });
    return charges.filter((c) => c.visitId === visit && isCollectable(c));
  }

  function submit(andCollect: boolean) {
    if (!visitId) return;
    create.mutate(
      { visitId, testIds: value.testIds, profileIds: value.profileIds, notes: notes.trim() || null },
      {
        onSuccess: async () => {
          setValue(EMPTY);
          setNotes("");
          if (!andCollect || !patientId) {
            toast.success("Lab order placed — charges added as unpaid");
            return;
          }
          try {
            const charges = await chargesToCollect(visitId, patientId);
            if (charges.length === 0) toast.success("Lab order placed — nothing left to collect");
            else setCollect({ patientId, charges });
          } catch (error) {
            toast.error(error instanceof Error ? error.message : "Could not load the charges");
          }
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  return {
    tests,
    profiles,
    selection,
    notes,
    setNotes,
    create,
    walkIn,
    submit,
    collect,
    closeCollect: () => setCollect(null),
  };
}
