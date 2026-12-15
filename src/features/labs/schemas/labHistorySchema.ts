import { z } from "zod";

/** One earlier result of the same patient and test (`get_lab_history_for_report`). */
export const priorResultSchema = z.object({
  /** `YYYY-MM-DD`, hospital time. */
  orderDate: z.string(),
  resultValue: z.string(),
  numericValue: z.number().nullable(),
  flag: z.enum(["LOW", "HIGH", "Normal"]).nullable(),
});
export type PriorResult = z.infer<typeof priorResultSchema>;

export const testHistorySchema = z.object({
  labTestId: z.number(),
  testCode: z.string(),
  testName: z.string(),
  resultType: z.enum(["numeric", "positive_negative"]),
  /** Oldest first. */
  priorResults: z.array(priorResultSchema),
});
export type TestHistory = z.infer<typeof testHistorySchema>;

/** `lab_tests.method` for one test on the order. */
export const testMethodSchema = z.object({
  labTestId: z.number(),
  method: z.string().nullable(),
});
export type TestMethod = z.infer<typeof testMethodSchema>;

/** Sample/order sibling data the printed report needs beside the results. */
export const labReportMetaSchema = z.object({
  sampleType: z.string().nullable(),
  collectedAt: z.string().nullable(),
  receivedAt: z.string().nullable(),
  reportGeneratedAt: z.string().nullable(),
  /** The visit's doctor, or `"Self"` for a walk-in lab visit. */
  referredBy: z.string().nullable(),
  /** `data:image/png;base64,…` verification QR. */
  qrDataUri: z.string(),
  testMethods: z.array(testMethodSchema),
});
export type LabReportMeta = z.infer<typeof labReportMetaSchema>;

/** Reviewed-only interpretation text (`catalog_service::interpretations::reviewed_for`). */
export const labInterpretationSchema = z.object({
  id: z.number(),
  labTestId: z.number(),
  flag: z.enum(["low", "high", "critical_low", "critical_high"]),
  shortMeaning: z.string(),
  longMeaning: z.string().nullable(),
  severity: z.enum(["note", "warning", "urgent"]),
  reviewedByDoctorId: z.number().nullable(),
  reviewedAt: z.string().nullable(),
});
export type LabInterpretation = z.infer<typeof labInterpretationSchema>;

/** A current result's change against the immediately preceding one. */
export const deltaFlagSchema = z.object({
  percentChange: z.number(),
  significant: z.boolean(),
});
export type DeltaFlag = z.infer<typeof deltaFlagSchema>;

export const reportLabHistorySchema = z.object({
  /** Settings → Lab "Show prior results on lab reports". */
  enabled: z.boolean(),
  count: z.number(),
  tests: z.array(testHistorySchema),
  meta: labReportMetaSchema,
  interpretations: z.array(labInterpretationSchema),
  /** Keyed by test code. */
  deltaFlags: z.record(z.string(), deltaFlagSchema),
});
export type ReportLabHistory = z.infer<typeof reportLabHistorySchema>;
