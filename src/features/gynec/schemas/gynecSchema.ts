import { z } from "zod";

const text = z.string().nullable();
const int = z.number().int().nullable();
const num = z.number().nullable();

export const gestationSchema = z.object({
  weeks: z.number().int(),
  days: z.number().int(),
  effectiveEdd: z.string(),
});
export type Gestation = z.infer<typeof gestationSchema>;

export const pregnancySchema = z.object({
  id: z.number().int(),
  patientId: z.number().int(),
  lmpDate: z.string(),
  eddDate: z.string(),
  eddByScan: text,
  gravida: z.number().int(),
  para: z.number().int(),
  abortions: z.number().int(),
  living: z.number().int(),
  bloodGroup: text,
  highRisk: z.boolean(),
  highRiskReasons: z.array(z.string()),
  status: z.enum(["active", "delivered", "miscarried", "terminated", "transferred"]),
  statusNote: text,
  closedAt: text,
  createdAt: z.string(),
  obstetricCode: z.string(),
  gestation: gestationSchema.nullable(),
});
export type Pregnancy = z.infer<typeof pregnancySchema>;

export const ancValuesSchema = z.object({
  fundalHeightCm: int,
  fetalHeartRate: int,
  presentation: text,
  weightKg: num,
  bpSystolic: int,
  bpDiastolic: int,
  edema: text,
  proteinuria: text,
  hemoglobin: num,
  fetalMovement: text,
  ultrasoundAdvised: z.boolean(),
  notes: text,
});
export type AncValues = z.infer<typeof ancValuesSchema>;

export const ancVisitSchema = ancValuesSchema.extend({
  id: z.number().int(),
  pregnancyId: z.number().int(),
  visitId: z.number().int(),
  gestationWeeks: int,
  gestationDays: int,
  createdAt: z.string(),
  updatedAt: z.string(),
  doctorName: text,
});
export type AncVisit = z.infer<typeof ancVisitSchema>;

export const SCAN_TYPES = [
  "obstetric_early", "obstetric_dating", "obstetric_anomaly", "obstetric_growth", "obstetric_doppler",
  "pelvic", "transvaginal", "follicular_study", "other",
] as const;
export type ScanType = (typeof SCAN_TYPES)[number];

export const ultrasoundValuesSchema = z.object({
  patientId: z.number().int(),
  pregnancyId: int,
  visitId: int,
  scanDate: text,
  scanType: z.enum(SCAN_TYPES),
  referralReason: text,
  gestationalAgeWeeks: int,
  gestationalAgeDays: int,
  bpdMm: num,
  hcMm: num,
  acMm: num,
  flMm: num,
  efwGrams: int,
  afiCm: num,
  fetalHeartRate: int,
  placentaPosition: text,
  placentaGrade: text,
  fetalPresentation: text,
  numberOfFetuses: int,
  uterusSize: text,
  ovariesFindings: text,
  freeFluid: z.boolean(),
  findings: text,
  impression: text,
});
export type UltrasoundValues = z.infer<typeof ultrasoundValuesSchema>;

export const ultrasoundReportSchema = ultrasoundValuesSchema.extend({
  id: z.number().int(),
  patientName: z.string(),
  performedByName: text,
  imageCount: z.number().int(),
  signedAt: text,
  signedByName: text,
  reopenedAt: text,
  reopenReason: text,
  createdAt: z.string(),
});
export type UltrasoundReport = z.infer<typeof ultrasoundReportSchema>;

export const ultrasoundImageSchema = z.object({ index: z.number().int(), mime: z.string(), data: z.string() });

export const deliverySchema = z.object({
  id: z.number().int(),
  pregnancyId: z.number().int(),
  surgeryId: int,
  deliveryDate: text,
  deliveryType: z.string(),
  outcome: z.string(),
  babyWeightGrams: int,
  apgar1min: int,
  apgar5min: int,
  sex: text,
  complications: text,
  bloodLossMl: int,
  notes: text,
  deliveredByName: text,
  surgeryProcedure: text,
  createdAt: z.string(),
});
export type Delivery = z.infer<typeof deliverySchema>;

export const surgeryRefSchema = z.object({
  id: z.number().int(),
  procedureName: z.string(),
  scheduledDate: z.string(),
  status: z.string(),
});

export const pregnancyDetailSchema = z.object({
  pregnancy: pregnancySchema,
  ancVisits: z.array(ancVisitSchema),
  ultrasounds: z.array(ultrasoundReportSchema),
  deliveries: z.array(deliverySchema),
  surgeries: z.array(surgeryRefSchema),
});
export type PregnancyDetail = z.infer<typeof pregnancyDetailSchema>;

export const obstetricRecordSchema = z.object({
  patientId: z.number().int(),
  pregnancies: z.array(pregnancyDetailSchema),
  otherUltrasounds: z.array(ultrasoundReportSchema),
});
export type ObstetricRecord = z.infer<typeof obstetricRecordSchema>;

export const gynecContextSchema = z.object({
  enabled: z.boolean(),
  patientId: int,
  patientGender: text,
  activePregnancy: pregnancySchema.nullable(),
  anc: ancVisitSchema.nullable(),
  ultrasounds: z.array(ultrasoundReportSchema),
  suggestedComplaint: text,
});
export type GynecContext = z.infer<typeof gynecContextSchema>;

export const drugSafetySchema = z.object({
  drugName: z.string(),
  matched: text,
  genericName: text,
  category: text,
  severity: z.enum(["safe", "caution", "contraindicated", "unknown"]),
  note: text,
});
export type DrugSafety = z.infer<typeof drugSafetySchema>;
