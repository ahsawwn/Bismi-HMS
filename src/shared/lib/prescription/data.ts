import { format, isValid, parseISO } from "date-fns";
import { z } from "zod";

const optional = z.preprocess(
  (value) => (value === null || value === undefined ? null : String(value).trim() || null),
  z.string().nullable(),
);
const text = z.preprocess((value) => String(value ?? "").trim(), z.string());
/** `prescription.valid_days`'s seeded default (migration 066); the real fallback for an older
 * saved print with no `valid_days` field — never 0, which would misprint "Valid for 0 days". */
const DEFAULT_VALID_DAYS = 30;
const validDaysCount = z.preprocess(
  (value) =>
    value === null || value === undefined || value === "" ? DEFAULT_VALID_DAYS : Number(value),
  z.number().int(),
);
/** pdfme inputs are text, so the designer preview sends the lists as JSON. */
const fromJson = (value: unknown) =>
  typeof value === "string" ? (JSON.parse(value || "[]") as unknown) : (value ?? []);

export const prescriptionPrintItemSchema = z.object({
  medicineName: text,
  genericName: optional,
  dosage: optional,
  frequency: optional,
  duration: optional,
  notes: optional,
  /** What the catalogue drug is for; `null` for a free-typed item (066). */
  indication: optional,
  /** The catalogue's suggested instructions — distinct from `notes`, the
   * doctor's own free text for this line. */
  instructions: optional,
});

/** Present while the patient has an active pregnancy (gynec_service::prescription). */
export const prescriptionObstetricsSchema = z.object({
  obstetricCode: text,
  gestation: optional,
  edd: optional,
  pregnancyCautions: z.preprocess(fromJson, z.array(z.string())),
  nextAncOn: optional,
  ultrasoundAdvised: optional,
});
export type PrescriptionObstetrics = z.infer<typeof prescriptionObstetricsSchema>;
const fromJsonObject = (value: unknown) =>
  typeof value === "string" ? (value.trim() ? (JSON.parse(value) as unknown) : null) : (value ?? null);

/** `get_prescription_print_data`: the newest prescription on a visit. No prices. */
export const prescriptionPrintSchema = z.object({
  prescriptionId: z.coerce.number().int(),
  visitId: z.coerce.number().int(),
  hospitalName: text,
  createdAt: text,
  patientName: text,
  age: optional,
  gender: optional,
  cnic: optional,
  phone: optional,
  doctorName: optional,
  doctorSpecialty: optional,
  doctorPmdc: optional,
  complaints: optional,
  diagnosis: optional,
  advice: optional,
  followUpOn: optional,
  /** This visit's newest vitals as one line; null leaves the box out. */
  vitalsLine: optional,
  /** `patients.allergies`, shown prominently; `null` leaves the box out —
   * never defaults to "None". */
  allergies: optional,
  /** This visit's consult-level warning signs; `null` leaves the box out. */
  redFlags: optional,
  /** `prescription.default_red_flag_text` — always printed in the footer. */
  defaultRedFlagText: text,
  /** `prescription.valid_days` — how long the prescription is valid for. */
  validDays: validDaysCount,
  /** Anti-forgery verification QR; `null` only if the QR could not be built. */
  qrDataUri: optional,
  investigations: z.preprocess(fromJson, z.array(z.string())),
  items: z.preprocess(fromJson, z.array(prescriptionPrintItemSchema)),
  obstetrics: z.preprocess(fromJsonObject, prescriptionObstetricsSchema.nullable()),
});
export type PrescriptionPrint = z.infer<typeof prescriptionPrintSchema>;
export type PrescriptionPrintItem = z.infer<typeof prescriptionPrintItemSchema>;

export function parsePrescriptionPrint(data: Record<string, unknown>): PrescriptionPrint {
  return prescriptionPrintSchema.parse(data);
}

/** SQLite stamps are UTC without a zone; the paper shows the local day. */
export function stampDate(value: string, pattern = "dd-MMM-yyyy"): string {
  const date = parseISO(/[zZ]|[+-]\d\d:?\d\d$/.test(value) ? value : `${value.replace(" ", "T")}Z`);
  return isValid(date) ? format(date, pattern) : value;
}

export function dayLabel(value: string): string {
  const date = parseISO(value);
  return isValid(date) ? format(date, "dd-MMM-yyyy") : value;
}

export function withTitle(name: string): string {
  return /^dr\b/i.test(name) ? name : `Dr. ${name}`;
}

function capitalise(value: string): string {
  return value.charAt(0).toUpperCase() + value.slice(1);
}

/** Values for the fields that print once, where the designer placed them. */
export function headerFields(data: PrescriptionPrint): Record<string, string> {
  const meta = [`Rx #: ${data.prescriptionId} · ${stampDate(data.createdAt)}`];
  if (data.doctorName) meta.push(`Ref: ${withTitle(data.doctorName)}`);
  return {
    rxMeta: meta.join("\n"),
    patientName: data.patientName || "—",
    patientAge: data.age ?? "—",
    patientGender: data.gender ? capitalise(data.gender) : "—",
    patientCnic: data.cnic ?? "—",
    patientPhone: data.phone ?? "—",
  };
}
