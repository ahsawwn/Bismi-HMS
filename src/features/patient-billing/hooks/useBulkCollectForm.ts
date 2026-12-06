import { useState } from "react";

import { needsPhoneConfirmation, type PaymentMethod } from "@/features/payments/lib/methods";
import { paiseFromRupees, rupeesFromPaise } from "@/shared/components/ui/money-input";
import type { BillingCharge, BulkCollectInput } from "../schemas/patientBillingSchema";

export type SplitDraft = { key: number; method: PaymentMethod; rupees: string; reference: string };

let nextKey = 1;
const blankSplit = (paise: number): SplitDraft =>
  ({ key: nextKey++, method: "cash", rupees: rupeesFromPaise(paise), reference: "" });

/**
 * State of the bulk dialog. With one payment its amount always equals the
 * total; with more, "remaining" must reach zero before submitting. The server
 * spreads each payment oldest charge first, in the order shown.
 */
export function useBulkCollectForm(charges: BillingCharge[], requireReference: boolean) {
  const [payInFull, setPayInFull] = useState(true);
  const [perCharge, setPerCharge] = useState<Record<number, string>>({});
  const [splits, setSplits] = useState<SplitDraft[]>(() => [blankSplit(0)]);
  const [notes, setNotes] = useState("");
  const [confirmed, setConfirmed] = useState(false);
  const [dirty, setDirty] = useState(false);

  const amountOf = (charge: BillingCharge) =>
    payInFull ? charge.balancePaise : paiseFromRupees(perCharge[charge.id] ?? rupeesFromPaise(charge.balancePaise));
  const amounts = charges.map((charge) => ({ charge, paise: amountOf(charge) }));
  const total = amounts.reduce((sum, row) => sum + (Number.isFinite(row.paise) ? row.paise : 0), 0);
  const single = splits.length === 1;
  const splitPaise = splits.map((split, index) => (single && index === 0 ? total : paiseFromRupees(split.rupees)));
  const remaining = total - splitPaise.reduce((sum, paise) => sum + (Number.isFinite(paise) ? paise : 0), 0);

  const chargeErrors = amounts.map(({ charge, paise }) =>
    !Number.isFinite(paise) || paise < 0 ? "Enter an amount"
      : paise > charge.balancePaise ? `At most ${rupeesFromPaise(charge.balancePaise)}` : null);
  const splitErrors = splits.map((split, index) => {
    if (!Number.isFinite(splitPaise[index]) || splitPaise[index] <= 0) return "Enter an amount above zero";
    if (split.method !== "cash" && requireReference && !split.reference.trim()) return "Enter the reference";
    return null;
  });
  const needsConfirm = splits.some((split) => needsPhoneConfirmation(split.method));
  const canSubmit = total > 0 && remaining === 0 && chargeErrors.every((e) => !e)
    && splitErrors.every((e) => !e) && (!needsConfirm || confirmed);

  const touch = <T,>(set: (value: T) => void) => (value: T) => { setDirty(true); set(value); };

  function updateSplit(key: number, patch: Partial<Omit<SplitDraft, "key">>) {
    setDirty(true);
    setSplits((rows) => rows.map((row) => (row.key === key ? { ...row, ...patch } : row)));
  }

  /** The new payment takes what is left, or half of the last one. */
  function addSplit() {
    setDirty(true);
    setSplits((rows) => {
      const fixed = rows.length === 1 ? [{ ...rows[0], rupees: rupeesFromPaise(total) }] : rows;
      if (remaining > 0 && rows.length > 1) return [...fixed, blankSplit(remaining)];
      const last = fixed[fixed.length - 1];
      const lastPaise = paiseFromRupees(last.rupees);
      const half = Math.floor(lastPaise / 2);
      return [...fixed.slice(0, -1), { ...last, rupees: rupeesFromPaise(lastPaise - half) }, blankSplit(half)];
    });
  }

  function removeSplit(key: number) {
    setDirty(true);
    setSplits((rows) => (rows.length > 1 ? rows.filter((row) => row.key !== key) : rows));
  }

  function payload(patientId: number): BulkCollectInput {
    return {
      patientId,
      charges: amounts.filter((row) => row.paise > 0).map((row) => ({ chargeId: row.charge.id, amountPaise: row.paise })),
      splits: splits.map((split, index) => ({
        method: split.method,
        amountPaise: splitPaise[index],
        reference: split.method === "cash" ? null : split.reference.trim() || null,
      })),
      notes: notes.trim() || null,
    };
  }

  return {
    payInFull, setPayInFull: touch(setPayInFull),
    perCharge, setChargeAmount: (id: number, rupees: string) => { setDirty(true); setPerCharge((s) => ({ ...s, [id]: rupees })); },
    amounts, chargeErrors, total, splits, splitPaise, splitErrors, remaining, single,
    updateSplit, addSplit, removeSplit, notes, setNotes: touch(setNotes),
    needsConfirm, confirmed, setConfirmed, canSubmit, dirty, payload,
  };
}

export type BulkCollectForm = ReturnType<typeof useBulkCollectForm>;
