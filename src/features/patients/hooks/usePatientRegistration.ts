import { useEffect, useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";

import { useDebounced } from "@/features/payments/hooks/useDebounced";
import { queryKind, seedFrom } from "../lib/identity";
import {
  EMPTY_PATIENT_FORM,
  fieldsFromForm,
  newPatientFormSchema,
  type PatientFormValues,
} from "../schemas/patientFormSchema";
import type { CreatePatientInput } from "../schemas/patientSchema";
import { useIdentityGuard } from "./useIdentityGuard";
import { useSearchPatients } from "./usePatients";

/**
 * One screen for finding or registering a patient: the search box, what it
 * found, and the create form that opens by itself when nothing matches.
 */
export function usePatientRegistration(initialQuery = "") {
  const [query, setQuery] = useState(initialQuery);
  const [creating, setCreating] = useState(false);
  const form = useForm<PatientFormValues>({
    resolver: zodResolver(newPatientFormSchema),
    defaultValues: EMPTY_PATIENT_FORM,
  });
  const guard = useIdentityGuard(form.watch("cnic"), form.watch("phone"));

  const kind = queryKind(query);
  // A complete CNIC or phone is looked up at once; a name waits for a pause.
  const paused = useDebounced(query, 250);
  const term = (kind === "cnic" || kind === "phone" ? query : paused).trim();
  const search = useSearchPatients(term);
  const settled = term === query.trim() && search.isSuccess;
  const matches = settled ? search.data : [];
  const notFound = settled && term.length >= 3 && search.data.length === 0;
  const { isDirty, dirtyFields } = form.formState;

  // Keeps the create form in step with the search, but never over what the
  // desk has already typed into it.
  useEffect(() => {
    if (!settled) return;
    if (notFound) {
      setCreating(true);
      const seed = seedFrom(term);
      if (!dirtyFields.cnic) form.setValue("cnic", seed.cnic ?? "");
      if (!dirtyFields.phone) form.setValue("phone", seed.phone ?? "");
      if (!dirtyFields.name) form.setValue("name", seed.name ?? "");
    } else if (!isDirty) {
      setCreating(false);
    }
    // Only a new search result moves the form.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [settled, notFound, term]);

  function reset() {
    setQuery("");
    setCreating(false);
    form.reset(EMPTY_PATIENT_FORM);
  }

  return {
    query,
    setQuery,
    kind,
    matches,
    notFound,
    searching: query.trim().length >= 2 && !settled && !search.isError,
    error: search.error,
    creating,
    startCreating: () => {
      const seed = seedFrom(query);
      for (const key of ["cnic", "phone", "name"] as const) {
        if (!dirtyFields[key]) form.setValue(key, seed[key] ?? "");
      }
      setCreating(true);
    },
    stopCreating: () => {
      form.reset(EMPTY_PATIENT_FORM);
      setCreating(false);
    },
    form,
    guard,
    reset,
    toInput: (values: PatientFormValues): CreatePatientInput => ({
      ...fieldsFromForm(values, true),
      allowSharedPhone: guard.allowSharedPhone,
    }),
  };
}

export type PatientRegistration = ReturnType<typeof usePatientRegistration>;
