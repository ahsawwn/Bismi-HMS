import type { ScanType } from "../schemas/gynecSchema";

export const SCAN_LABELS: Record<ScanType, string> = {
  obstetric_early: "Early pregnancy scan",
  obstetric_dating: "Dating scan",
  obstetric_anomaly: "Anomaly scan",
  obstetric_growth: "Growth scan",
  obstetric_doppler: "Doppler scan",
  pelvic: "Pelvic ultrasound",
  transvaginal: "Transvaginal ultrasound",
  follicular_study: "Follicular study",
  other: "Other",
};

export const isObstetric = (scanType: string) => scanType.startsWith("obstetric_");

export const PRESENTATIONS = ["cephalic", "breech", "transverse", "variable"];
export const EDEMA = ["none", "mild", "moderate", "severe"];
export const PROTEINURIA = ["nil", "trace", "1+", "2+", "3+"];
export const FETAL_MOVEMENT = ["normal", "reduced", "absent"];
export const PLACENTA_POSITIONS = ["anterior", "posterior", "fundal", "low lying", "previa"];
export const PLACENTA_GRADES = ["0", "I", "II", "III"];
export const BLOOD_GROUPS = ["A+", "A-", "B+", "B-", "AB+", "AB-", "O+", "O-"];

export const DELIVERY_TYPES: Record<string, string> = {
  svd: "Normal vaginal (SVD)",
  assisted_vaginal: "Assisted vaginal",
  c_section: "C-section",
  breech: "Breech",
  forceps: "Forceps",
  vacuum: "Vacuum",
};

export const OUTCOMES: Record<string, string> = {
  live_birth: "Live birth",
  stillbirth: "Stillbirth",
  multiple_live: "Multiple, all live",
  multiple_mixed: "Multiple, mixed outcome",
};

export const STATUS_LABELS: Record<string, string> = {
  active: "Active",
  delivered: "Delivered",
  miscarried: "Miscarried",
  terminated: "Terminated",
  transferred: "Transferred",
};

export const capitalise = (value: string | null | undefined) =>
  value ? value.charAt(0).toUpperCase() + value.slice(1) : "—";

/** "G2 P1 A0 L1 — 14w 2d — EDD 08 Jun 2026". */
export function gestationLabel(g: { weeks: number; days: number } | null): string {
  return g ? `${g.weeks}w ${g.days}d` : "—";
}
