import type { Vitals } from "../schemas/nursingSchema";

/** Adult clinical limits; outside them a reading is flagged (never blocked). Mirrors the phone. */
const LIMITS = {
  temperatureC: [36, 37.9],
  pulseBpm: [60, 100],
  bpSystolic: [90, 140],
  bpDiastolic: [60, 90],
  spo2: [94, 100],
  respiratoryRate: [12, 20],
  bloodSugarMgdl: [70, 180],
  painScore: [0, 6],
} as const;

export type FlaggedField = keyof typeof LIMITS;

export function isAbnormal(field: FlaggedField, value: number | null): boolean {
  if (value === null) return false;
  const [low, high] = LIMITS[field];
  return value < low || value > high;
}

export interface Reading {
  label: string;
  value: string;
  abnormal: boolean;
}

/** The readings present on one entry, in chart order. */
export function readingsOf(v: Vitals): Reading[] {
  const out: Reading[] = [];
  const add = (label: string, value: number | null, unit: string, field?: FlaggedField) => {
    if (value === null) return;
    out.push({ label, value: `${value}${unit}`, abnormal: field ? isAbnormal(field, value) : false });
  };
  add("Temp", v.temperatureC, " °C", "temperatureC");
  add("Pulse", v.pulseBpm, " bpm", "pulseBpm");
  if (v.bpSystolic !== null && v.bpDiastolic !== null) {
    out.push({
      label: "BP",
      value: `${v.bpSystolic}/${v.bpDiastolic}`,
      abnormal: isAbnormal("bpSystolic", v.bpSystolic) || isAbnormal("bpDiastolic", v.bpDiastolic),
    });
  }
  add("SpO₂", v.spo2, "%", "spo2");
  add("RR", v.respiratoryRate, "/min", "respiratoryRate");
  add("Sugar", v.bloodSugarMgdl, " mg/dL", "bloodSugarMgdl");
  add("Weight", v.weightKg, " kg");
  add("Pain", v.painScore, "/10", "painScore");
  return out;
}
