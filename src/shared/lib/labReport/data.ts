import { format, isValid, parseISO } from "date-fns";
import { z } from "zod";

/** Reference of a positive/negative test: a positive result is the abnormal finding. */
export const EXPECTED_NEGATIVE = "Expected: Negative";

const testSchema = z.object({
  name: z.string().min(1),
  category: z.string().nullish(),
  profile: z.string().nullish(),
  result: z.union([z.string(), z.number()]).nullish(),
  unit: z.string().nullish(),
  reference: z.string().nullish(),
  refMin: z.number().nullish(),
  refMax: z.number().nullish(),
  flag: z.enum(["low", "high", "normal"]).nullish(),
  /** The lab's remark, printed under the test name. */
  note: z.string().nullish(),
  calculated: z.boolean().default(false),
  /** Earlier results, oldest first. The report adds the current one. */
  history: z.array(z.object({ date: z.string(), value: z.number() })).default([]),
  /** "Trend: 10.2 → 9.8 → 12.4" or "Previous: Negative", printed under the test. */
  trend: z.string().nullish(),
});
export type LabReportTest = z.infer<typeof testSchema>;

const text = z.preprocess((value) => String(value ?? "").trim(), z.string());
const fromJson = (value: unknown) =>
  typeof value === "string" ? (JSON.parse(value || "[]") as unknown) : (value ?? []);

const reportSchema = z.object({
  patient_name: text,
  age: text,
  gender: text,
  cnic: text,
  visit_date: text,
  invoice_number: text,
  lab_order_short_id: text,
  doctor_name: text,
  pathologist_name: text,
  pathologist_pmdc: text,
  show_hospital_header: z.preprocess((value) => value === true || value === "true", z.boolean()),
  hospital_name: text,
  hospital_address: text,
  /** Settings → Lab "Show prior results"; templates saved before it default to on. */
  show_trend: z.preprocess((value) => value !== false && value !== "false", z.boolean()),
  /** "Prior results shown from: …", blank without priors. */
  prior_dates_note: text,
  tests: z.preprocess(fromJson, z.array(testSchema)),
});
export type LabReportData = z.infer<typeof reportSchema>;

export function parseLabReport(data: Record<string, unknown>): LabReportData {
  return reportSchema.parse(data);
}

export function reportDate(value: string): string {
  const date = parseISO(value);
  return isValid(date) ? format(date, "dd-MMM-yyyy") : value || "—";
}

function withTitle(name: string): string {
  return /^dr\b/i.test(name) ? name : `Dr. ${name}`;
}

/** Values for the designer fields that print once per report. */
export function reportFields(data: LabReportData): Record<string, string> {
  return {
    patient: data.patient_name || "—",
    ageGender: `${data.age ? `${data.age} Y` : "—"} / ${data.gender || "—"}`,
    cnic: data.cnic || "—",
    date: reportDate(data.visit_date),
    reportNo: data.invoice_number || data.lab_order_short_id || "—",
    referredBy: data.doctor_name || "—",
    signatureName: data.pathologist_name ? withTitle(data.pathologist_name) : "",
    signaturePmdc: data.pathologist_pmdc ? `PMDC: ${data.pathologist_pmdc}` : "",
  };
}
