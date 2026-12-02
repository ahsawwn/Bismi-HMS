import { z } from "zod";

import { idSchema } from "@/shared/schemas/primitives";

export const ivSlipItemSchema = z.object({
  fluid: z.string(),
  volume: z.string().nullable(),
  rate: z.string().nullable(),
  duration: z.string().nullable(),
  additives: z.array(z.string()),
  notes: z.string().nullable(),
});

/** `get_iv_slip_data`: every IV order on the visit, for one combined slip. No prices. */
export const ivSlipSchema = z.object({
  visitId: idSchema,
  hospitalName: z.string(),
  tokenLabel: z.string().nullable(),
  date: z.string(),
  time: z.string(),
  patientName: z.string(),
  cnic: z.string().nullable(),
  doctorName: z.string(),
  items: z.array(ivSlipItemSchema).min(1),
  verificationCode: z.string().length(6),
});
export type IvSlip = z.infer<typeof ivSlipSchema>;
export type IvSlipItem = z.infer<typeof ivSlipItemSchema>;
