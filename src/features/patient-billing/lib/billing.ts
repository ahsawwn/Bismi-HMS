import { differenceInCalendarDays, subDays } from "date-fns";

import { parseIsoDate, toIsoDate } from "@/shared/components/ui/date-picker";
import type { BillingCharge, ChargeFilter } from "../schemas/patientBillingSchema";

/** Rs 5,000 in paise: at or above it the outstanding figure turns red. */
export const HIGH_BALANCE_PAISE = 500_000;

export function defaultFilter(): ChargeFilter {
  const today = new Date();
  return { status: "unpaid", from: toIsoDate(subDays(today, 90)), to: toIsoDate(today), includeVoided: false };
}

export function daysSince(date: string): number {
  const parsed = parseIsoDate(date);
  return parsed ? Math.max(0, differenceInCalendarDays(new Date(), parsed)) : 0;
}

/** Green when nothing is owed, amber below Rs 5,000, red from there. */
export function outstandingTone(paise: number): string {
  if (paise <= 0) return "text-emerald-700 dark:text-emerald-400";
  if (paise < HIGH_BALANCE_PAISE) return "text-amber-700 dark:text-amber-400";
  return "text-red-700 dark:text-red-400";
}

export function isCollectable(charge: BillingCharge): boolean {
  return charge.status !== "voided" && charge.balancePaise > 0;
}

export type VisitGroup = {
  visitId: number;
  businessDate: string;
  label: string;
  doctorName: string | null;
  charges: BillingCharge[];
  balancePaise: number;
};

/** Charges arrive oldest first; groups keep that order. */
export function groupByVisit(charges: BillingCharge[]): VisitGroup[] {
  const groups = new Map<number, VisitGroup>();
  for (const charge of charges) {
    let group = groups.get(charge.visitId);
    if (!group) {
      group = {
        visitId: charge.visitId,
        businessDate: charge.businessDate,
        label: charge.invoiceNumber ?? `Visit #${charge.visitId}`,
        doctorName: charge.doctorName,
        charges: [],
        balancePaise: 0,
      };
      groups.set(charge.visitId, group);
    }
    group.charges.push(charge);
    if (isCollectable(charge)) group.balancePaise += charge.balancePaise;
  }
  return [...groups.values()];
}
