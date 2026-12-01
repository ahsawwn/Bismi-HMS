import { useState } from "react";

import { isCnic, isMobile } from "../lib/identity";
import type { Patient } from "../schemas/patientSchema";
import { useIdentityCheck } from "./usePatients";

export type IdentityVerdict =
  | { kind: "clear" }
  | { kind: "checking" }
  | { kind: "exists"; owner: Patient }
  | { kind: "conflict"; phoneOwner: Patient; cnicOwner: Patient }
  | { kind: "shared"; owner: Patient; others: number };

/**
 * Live answer to "may this CNIC and phone be saved?". The server checks again
 * on save; this only explains the problem before the desk presses the button.
 */
export function useIdentityGuard(cnic: string, phone: string, excludeId: number | null = null) {
  const [confirmedPhone, setConfirmedPhone] = useState<string | null>(null);
  const check = useIdentityCheck(
    isCnic(cnic) ? cnic : null,
    isMobile(phone) ? phone : null,
    excludeId,
  );

  let verdict: IdentityVerdict = { kind: "clear" };
  const confirmed = confirmedPhone !== null && confirmedPhone === phone;
  if (isCnic(cnic) || isMobile(phone)) {
    if (check.isPending) verdict = { kind: "checking" };
    else if (check.data) {
      const { cnicMatch, phoneMatches } = check.data;
      const [first] = phoneMatches;
      if (cnicMatch && first && !phoneMatches.some((other) => other.id === cnicMatch.id)) {
        verdict = { kind: "conflict", phoneOwner: first, cnicOwner: cnicMatch };
      } else if (cnicMatch) verdict = { kind: "exists", owner: cnicMatch };
      else if (first && !confirmed) {
        verdict = { kind: "shared", owner: first, others: phoneMatches.length - 1 };
      }
    }
  }
  return {
    verdict,
    /** A failed check does not block: the server repeats it on save. */
    blocked: verdict.kind !== "clear",
    allowSharedPhone: confirmed,
    confirmDifferentPerson: () => setConfirmedPhone(phone),
  };
}

export type IdentityGuard = ReturnType<typeof useIdentityGuard>;
