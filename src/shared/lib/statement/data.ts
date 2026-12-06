import { z } from "zod";

import { dayLabel } from "../prescription/data";

const optional = z.preprocess(
  (value) => (value === null || value === undefined ? null : String(value).trim() || null),
  z.string().nullable(),
);
const text = z.preprocess((value) => String(value ?? "").trim(), z.string());
const paise = z.coerce.number().int();
/** pdfme inputs are text, so the designer preview sends the lists as JSON. */
const fromJson = (value: unknown) =>
  typeof value === "string" ? (JSON.parse(value || "[]") as unknown) : (value ?? []);

const chargeSchema = z.object({
  description: text,
  amountPaise: paise,
  paidPaise: paise,
  balancePaise: paise,
});

const visitSchema = z.object({
  visitId: z.coerce.number().int(),
  label: text,
  businessDate: text,
  doctorName: optional,
  charges: z.array(chargeSchema),
  amountPaise: paise,
  paidPaise: paise,
  balancePaise: paise,
});
export type StatementVisit = z.infer<typeof visitSchema>;

const paymentSchema = z.object({
  businessDate: text,
  method: text,
  chargeDescription: text,
  reference: optional,
  amountPaise: paise,
  reversal: z.boolean(),
});
export type StatementPayment = z.infer<typeof paymentSchema>;

/** `get_patient_statement_data`: standing charges in a date range and their payments. */
export const statementDataSchema = z.object({
  hospitalName: text,
  patientId: z.coerce.number().int(),
  patientName: text,
  cnic: optional,
  phone: optional,
  fromDate: text,
  toDate: text,
  totalBilledPaise: paise,
  totalPaidPaise: paise,
  outstandingPaise: paise,
  visits: z.preprocess(fromJson, z.array(visitSchema)),
  payments: z.preprocess(fromJson, z.array(paymentSchema)),
});
export type StatementData = z.infer<typeof statementDataSchema>;

/** Values for the fields that print once, where the designer placed them. */
export function headerFields(data: StatementData, money: (paise: number) => string): Record<string, string> {
  return {
    statementMeta: `Period: ${dayLabel(data.fromDate)} to ${dayLabel(data.toDate)}\nPatient #${data.patientId}`,
    patientName: data.patientName || "—",
    patientCnic: data.cnic ?? "—",
    patientPhone: data.phone ?? "—",
    summaryBilled: money(data.totalBilledPaise),
    summaryPaid: money(data.totalPaidPaise),
    summaryOutstanding: money(data.outstandingPaise),
  };
}
