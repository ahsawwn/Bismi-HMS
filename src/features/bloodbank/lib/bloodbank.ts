import type { StatusKind } from "@/shared/components/ui/status-badge";

export const COMPONENT_LABEL: Record<string, string> = {
  whole: "Whole blood",
  prbc: "PRBC",
  ffp: "FFP",
  platelets: "Platelets",
  cryo: "Cryo",
};

export const METHOD_LABEL: Record<string, string> = {
  immediate_spin: "Immediate spin",
  gel_card: "Gel card",
  tube: "Tube",
  iAT: "Indirect antiglobulin (IAT)",
};

export const REACTION_LABEL: Record<string, string> = {
  mild_febrile: "Mild febrile",
  allergic: "Allergic",
  hemolytic: "Hemolytic",
  trali: "TRALI",
  other: "Other",
};

export const componentLabel = (component: string) => COMPONENT_LABEL[component] ?? component;

export const label = (value: string) => value.replace(/_/g, " ");

/** Badge colour for unit and request statuses. */
export function statusKind(status: string): StatusKind {
  switch (status) {
    case "available":
    case "transfused":
      return "active";
    case "pending":
    case "reserved":
    case "crossmatched":
    case "matched":
    case "partially_transfused":
      return "pending";
    case "issued":
      return "finalized";
    case "expired":
    case "rejected":
      return "overdue";
    default:
      return "inactive";
  }
}

export function urgencyKind(urgency: string): StatusKind {
  if (urgency === "emergency") return "overdue";
  if (urgency === "urgent") return "pending";
  return "inactive";
}

/** Green comfortably in date, amber inside the warning window, red past expiry. */
export function expiryTone(daysToExpiry: number, warningDays: number): string {
  if (daysToExpiry < 0) return "text-destructive font-medium";
  if (daysToExpiry <= warningDays) return "text-amber-600 dark:text-amber-400 font-medium";
  return "text-emerald-700 dark:text-emerald-400";
}

export function expiryText(daysToExpiry: number): string {
  if (daysToExpiry < 0) return "EXPIRED";
  if (daysToExpiry === 0) return "expires today";
  return `${daysToExpiry} day${daysToExpiry === 1 ? "" : "s"} left`;
}

/** SQLite UTC "YYYY-MM-DD HH:MM:SS" → local date and time. */
export function localStamp(utc: string | null | undefined): string {
  if (!utc) return "—";
  const date = new Date(`${utc.replace(" ", "T")}Z`);
  return Number.isNaN(date.getTime())
    ? utc
    : date.toLocaleString(undefined, { day: "2-digit", month: "short", hour: "2-digit", minute: "2-digit" });
}

export function vitalsText(vitals: { temp?: number | null; bp?: string | null; pulse?: number | null; spo2?: number | null } | null) {
  if (!vitals) return "—";
  const parts = [
    vitals.temp != null && `T ${vitals.temp.toFixed(1)}°C`,
    vitals.bp && `BP ${vitals.bp}`,
    vitals.pulse != null && `P ${vitals.pulse}`,
    vitals.spo2 != null && `SpO₂ ${vitals.spo2}%`,
  ].filter(Boolean);
  return parts.length ? parts.join(" · ") : "—";
}
