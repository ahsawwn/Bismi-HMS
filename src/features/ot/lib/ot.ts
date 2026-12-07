import type { Phase, Surgery } from "../schemas/otSchema";

export const STATUS_LABEL: Record<Surgery["status"], string> = {
  scheduled: "Scheduled",
  pre_op: "Pre-op",
  in_progress: "In progress",
  completed: "Completed",
  cancelled: "Cancelled",
  postponed: "Postponed",
};

/** Token classes only (no hard-coded colours). */
export const STATUS_CLASS: Record<Surgery["status"], string> = {
  scheduled: "bg-secondary text-secondary-foreground",
  pre_op: "bg-accent text-accent-foreground",
  in_progress: "bg-primary text-primary-foreground",
  completed: "bg-muted text-foreground",
  cancelled: "bg-muted text-muted-foreground line-through",
  postponed: "bg-secondary text-muted-foreground",
};

export const PHASE_TITLE: Record<Phase, string> = {
  signin: "Sign-in — before induction",
  timeout: "Time-out — before incision",
  signout: "Sign-out — before leaving the OT",
};

export const ITEM_LABEL: Record<string, string> = {
  patient_identity_confirmed: "Patient identity confirmed",
  site_confirmed: "Surgical site confirmed / marked",
  consent_signed: "Consent signed",
  allergies_checked: "Allergies checked",
  difficult_airway_risk: "Difficult airway / aspiration risk assessed",
  blood_loss_risk: "Risk of >500 ml blood loss assessed",
  team_introductions: "Team introduced by name and role",
  patient_name_confirmed: "Patient name confirmed",
  procedure_confirmed: "Procedure and site confirmed",
  critical_events_reviewed: "Anticipated critical events reviewed",
  imaging_displayed: "Essential imaging displayed (or N/A)",
  antibiotic_given: "Antibiotic prophylaxis in the last 60 min",
  procedure_named: "Procedure name recorded",
  instrument_count_correct: "Instrument, sponge and needle counts correct",
  specimen_labeled: "Specimen labelled (or N/A)",
  equipment_issues: "Equipment problems addressed",
  recovery_plan_reviewed: "Recovery and post-op plan reviewed",
};

/** "Dr Ahmed" for "Ahmed"; names already stored as "Dr. Ahmed" stay as they are. */
export const drName = (name: string | null | undefined) =>
  !name ? "" : /^dr\.?\s/i.test(name.trim()) ? name.trim() : `Dr ${name.trim()}`;

export const titleCase = (value: string | null | undefined) =>
  value ? value.replace(/_/g, " ").replace(/^\w/, (c) => c.toUpperCase()) : "—";

export function minutesOf(start: string | null): number | null {
  const match = start?.match(/^(\d{2}):(\d{2})$/);
  return match ? Number(match[1]) * 60 + Number(match[2]) : null;
}

export function clock(minutes: number): string {
  const m = ((minutes % 1440) + 1440) % 1440;
  return `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
}

export function timeRange(surgery: Surgery): string {
  const start = minutesOf(surgery.scheduledStart);
  return start === null ? "—" : `${clock(start)}–${clock(start + surgery.scheduledDurationMinutes)}`;
}

/** SQLite UTC stamp → local display. */
export function localStamp(stamp: string | null | undefined): string {
  if (!stamp) return "—";
  const date = new Date(`${stamp.replace(" ", "T")}Z`);
  return Number.isNaN(date.getTime()) ? stamp : date.toLocaleString([], { dateStyle: "medium", timeStyle: "short" });
}

export const isEditable = (surgery: Surgery) =>
  ["scheduled", "pre_op", "postponed"].includes(surgery.status) && !surgery.surgeonSignatureAt;
