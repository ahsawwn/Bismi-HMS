import { z } from "zod";

import { SCAN_TYPES } from "./gynecSchema";

/** Number inputs arrive as strings; blank means "not recorded". */
const optionalNumber = (min: number, max: number, label: string, integer = true) =>
  z.preprocess(
    (value) => (value === "" || value === null || value === undefined ? null : Number(value)),
    z
      .number({ error: `${label} must be a number` })
      .min(min, `${label} must be at least ${min}`)
      .max(max, `${label} must be at most ${max}`)
      .refine((v) => !integer || Number.isInteger(v), `${label} must be a whole number`)
      .nullable(),
  );
const optionalText = z.preprocess(
  (value) => (typeof value === "string" && value.trim() !== "" ? value.trim() : null),
  z.string().max(2000).nullable(),
);
const count = (label: string, min = 0) =>
  z.preprocess((value) => Number(value), z.number().int().min(min, `${label} must be at least ${min}`).max(30));

export const pregnancyFormSchema = z
  .object({
    lmpDate: z.string().min(1, "LMP is required"),
    eddByScan: z.string().nullable(),
    gravida: count("Gravida", 1),
    para: count("Para"),
    abortions: count("Abortions"),
    living: count("Living"),
    bloodGroup: z.string().nullable(),
    highRisk: z.boolean(),
    highRiskReasons: z.string(),
  })
  .refine((v) => v.para + v.abortions <= v.gravida, {
    path: ["para"],
    message: "Para + abortions cannot exceed gravida",
  });
export type PregnancyForm = z.input<typeof pregnancyFormSchema>;
export type PregnancyFormValues = z.output<typeof pregnancyFormSchema>;

export const ancFormSchema = z.object({
  fundalHeightCm: optionalNumber(5, 50, "Fundal height"),
  fetalHeartRate: optionalNumber(50, 240, "FHR"),
  presentation: optionalText,
  weightKg: optionalNumber(25, 250, "Weight", false),
  bpSystolic: optionalNumber(50, 260, "Systolic BP"),
  bpDiastolic: optionalNumber(20, 180, "Diastolic BP"),
  edema: optionalText,
  proteinuria: optionalText,
  hemoglobin: optionalNumber(2, 25, "Hb", false),
  fetalMovement: optionalText,
  ultrasoundAdvised: z.boolean(),
  notes: optionalText,
});
export type AncForm = z.input<typeof ancFormSchema>;

export const ultrasoundFormSchema = z.object({
  scanType: z.enum(SCAN_TYPES),
  pregnancyId: z.number().int().nullable(),
  scanDate: z.string().nullable(),
  referralReason: optionalText,
  gestationalAgeWeeks: optionalNumber(0, 45, "Weeks"),
  gestationalAgeDays: optionalNumber(0, 6, "Days"),
  bpdMm: optionalNumber(5, 120, "BPD", false),
  hcMm: optionalNumber(20, 400, "HC", false),
  acMm: optionalNumber(20, 450, "AC", false),
  flMm: optionalNumber(2, 90, "FL", false),
  efwGrams: optionalNumber(1, 7000, "EFW"),
  afiCm: optionalNumber(0, 50, "AFI", false),
  fetalHeartRate: optionalNumber(50, 240, "FHR"),
  placentaPosition: optionalText,
  placentaGrade: optionalText,
  fetalPresentation: optionalText,
  numberOfFetuses: optionalNumber(1, 6, "Fetuses"),
  uterusSize: optionalText,
  ovariesFindings: optionalText,
  freeFluid: z.boolean(),
  findings: optionalText,
  impression: optionalText,
});
export type UltrasoundForm = z.input<typeof ultrasoundFormSchema>;
export type UltrasoundFormValues = z.output<typeof ultrasoundFormSchema>;

export const deliveryFormSchema = z.object({
  deliveryDate: z.string().nullable(),
  deliveryType: z.enum(["svd", "assisted_vaginal", "c_section", "breech", "forceps", "vacuum"]),
  outcome: z.enum(["live_birth", "stillbirth", "multiple_live", "multiple_mixed"]),
  babyWeightGrams: optionalNumber(200, 7000, "Baby weight"),
  apgar1min: optionalNumber(0, 10, "Apgar 1 min"),
  apgar5min: optionalNumber(0, 10, "Apgar 5 min"),
  sex: optionalText,
  surgeryId: z.number().int().nullable(),
  complications: optionalText,
  bloodLossMl: optionalNumber(0, 10000, "Blood loss"),
  notes: optionalText,
});
export type DeliveryForm = z.input<typeof deliveryFormSchema>;
export type DeliveryFormValues = z.output<typeof deliveryFormSchema>;
