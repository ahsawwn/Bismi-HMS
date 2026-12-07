import { differenceInCalendarDays, isValid, parseISO } from "date-fns";

/**
 * Display-only aids (Hadlock), mirrored from `gynec_service/biometry.rs`.
 * They never label a value normal or abnormal.
 */
export type Measure = "bpd" | "hc" | "ac" | "fl";

export function gaWeeks(kind: Measure, mm: number | null | undefined): number | null {
  if (mm === null || mm === undefined || !(mm > 0)) return null;
  const cm = mm / 10;
  const weeks = {
    bpd: 9.54 + 1.482 * cm + 0.1676 * cm * cm,
    hc: 8.96 + 0.54 * cm + 0.0003 * cm ** 3,
    ac: 8.14 + 0.753 * cm + 0.0036 * cm * cm,
    fl: 10.35 + 2.46 * cm + 0.17 * cm * cm,
  }[kind];
  return weeks >= 8 && weeks <= 44 ? weeks : null;
}

export function weeksLabel(weeks: number): string {
  const total = Math.round(weeks * 7);
  return `${Math.floor(total / 7)}w ${total % 7}d`;
}

function normalCdf(z: number): number {
  const t = 1 / (1 + (0.3275911 * Math.abs(z)) / Math.SQRT2);
  const poly = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
  const erf = 1 - poly * Math.exp(-(z * z) / 2);
  return z >= 0 ? 0.5 * (1 + erf) : 0.5 * (1 - erf);
}

/** Rough EFW centile (Hadlock 1991 median, 12% SD); null outside 14–42 weeks. */
export function efwPercentile(efw: number | null, weeks: number | null, days: number | null): number | null {
  if (!efw || efw <= 0 || weeks === null) return null;
  const ga = weeks + (days ?? 0) / 7;
  if (ga < 14 || ga > 42) return null;
  const median = Math.exp(0.578 + 0.332 * ga - 0.00354 * ga * ga);
  const centile = Math.round(normalCdf((efw - median) / (0.12 * median)) * 100);
  return Math.min(99, Math.max(1, centile));
}

/** Gestation on `on` from the effective EDD (280 − days to EDD). */
export function gestationFromEdd(edd: string, on: string | Date = new Date()): { weeks: number; days: number } | null {
  const due = parseISO(edd);
  const day = typeof on === "string" ? parseISO(on) : on;
  if (!isValid(due) || !isValid(day)) return null;
  const total = Math.max(0, 280 - differenceInCalendarDays(due, day));
  return { weeks: Math.floor(total / 7), days: total % 7 };
}
