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

export const reportLabHistorySchema = z.object({
  /** Settings → Lab "Show prior results on lab reports". */
  enabled: z.boolean(),
  count: z.number(),
  tests: z.array(testHistorySchema),
});
export type ReportLabHistory = z.infer<typeof reportLabHistorySchema>;
