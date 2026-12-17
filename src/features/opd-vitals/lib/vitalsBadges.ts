import type { VisitVitals, VitalsThresholds } from "../schemas/opdVitalsSchema";

/** One abnormal-vitals flag: informational only, never blocks anything.
 * Mirrors `flutter-app/lib/features/opd_vitals/opd_vitals_rules.dart::vitalsBadges`
 * against the same server-settings thresholds — change both together. */
export interface VitalsBadge {
  label: string;
  critical: boolean;
}

export function vitalsBadges(v: VisitVitals, t: VitalsThresholds): VitalsBadge[] {
  const badges: VitalsBadge[] = [];
  const { bpSystolic: sys, bpDiastolic: dia } = v;
  if (sys != null || dia != null) {
    const crisis = (sys != null && sys > t.bpSystolicCrisis) || (dia != null && dia > t.bpDiastolicCrisis);
    const high = (sys != null && sys > t.bpSystolicMax) || (dia != null && dia > t.bpDiastolicMax);
    if (crisis) badges.push({ label: "Hypertensive crisis", critical: true });
    else if (high) badges.push({ label: "High BP", critical: false });
  }

  if (v.temperatureC != null) {
    const fahrenheit = (v.temperatureC * 9) / 5 + 32;
    if (fahrenheit > t.tempFMax) badges.push({ label: "Fever", critical: true });
    else if (fahrenheit < t.tempFMin) badges.push({ label: "Hypothermia", critical: false });
  }

  if (v.pulseBpm != null) {
    if (v.pulseBpm > t.pulseMax) badges.push({ label: "Tachycardia", critical: false });
    else if (v.pulseBpm < t.pulseMin) badges.push({ label: "Bradycardia", critical: false });
  }

  if (v.spo2 != null && v.spo2 < t.spo2Min) badges.push({ label: "Low oxygen", critical: true });

  if (v.respiratoryRate != null && v.respiratoryRate > t.respMax) {
    badges.push({ label: "Tachypnea", critical: false });
  }

  return badges;
}
