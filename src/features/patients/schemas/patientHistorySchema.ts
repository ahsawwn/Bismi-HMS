import { z } from "zod";

import { visitChargeSchema, visitStatusSchema } from "@/features/visits/schemas/visitSchema";
import { idSchema, isoDateSchema, moneyPaiseSchema, signedMoneyPaiseSchema } from "@/shared/schemas/primitives";
import { patientSchema } from "./patientSchema";

export const identityMatchesSchema = z.object({
  cnicMatch: patientSchema.nullable(),
  phoneMatches: z.array(patientSchema),
});
export type IdentityMatches = z.infer<typeof identityMatchesSchema>;

export const openVisitSchema = z.object({
  visitId: idSchema,
  tokenLabel: z.string().nullable(),
  doctorName: z.string().nullable(),
});
export type OpenVisit = z.infer<typeof openVisitSchema>;

/** Money fields are absent for roles that must not see billing. */
export const patientVisitSchema = z.object({
  id: idSchema,
  businessDate: isoDateSchema,
  tokenLabel: z.string().nullable(),
  doctorName: z.string().nullable(),
  chiefComplaint: z.string().nullable(),
  status: visitStatusSchema,
  createdAt: z.string(),
  invoiceNumber: z.string().optional(),
  invoiceGeneratedAt: z.string().optional(),
  totalPaise: moneyPaiseSchema.optional(),
  paidPaise: signedMoneyPaiseSchema.optional(),
  balancePaise: signedMoneyPaiseSchema.optional(),
});
export type PatientVisit = z.infer<typeof patientVisitSchema>;

export const patientHistorySchema = z.object({
  visits: z.array(patientVisitSchema),
  money: z
    .object({
      billedPaise: moneyPaiseSchema,
      paidPaise: signedMoneyPaiseSchema,
      outstandingPaise: signedMoneyPaiseSchema,
    })
    .optional(),
  outstanding: z.array(visitChargeSchema).optional(),
});
export type PatientHistory = z.infer<typeof patientHistorySchema>;

export const importPatientRowSchema = z.object({
  line: z.number().int(),
  name: z.string(),
  cnic: z.string(),
  phone: z.string(),
  gender: z.string(),
  age: z.string(),
  address: z.string(),
  notes: z.string(),
});
export type ImportPatientRow = z.infer<typeof importPatientRowSchema>;

export const importReportSchema = z.object({
  total: z.number().int(),
  imported: z.number().int(),
  issues: z.array(
    z.object({
      line: z.number().int(),
      name: z.string(),
      kind: z.enum(["duplicate", "invalid"]),
      reason: z.string(),
    }),
  ),
});
export type ImportReport = z.infer<typeof importReportSchema>;
