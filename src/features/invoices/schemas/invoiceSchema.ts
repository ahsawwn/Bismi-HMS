import { z } from "zod";

import {
  visitChargeSchema,
  visitSchema,
} from "@/features/visits/schemas/visitSchema";
import { moneyPaiseSchema } from "@/shared/schemas/primitives";

export const invoiceSchema = visitSchema.extend({
  invoiceNumber: z.string().min(1),
  invoiceGeneratedAt: z.string().min(1),
  // Invoices are finance-only payloads, so billing fields are always present.
  totalPaise: moneyPaiseSchema,
});

export const invoiceDetailSchema = invoiceSchema.extend({
  charges: z.array(visitChargeSchema),
});

export type Invoice = z.infer<typeof invoiceSchema>;
export type InvoiceDetail = z.infer<typeof invoiceDetailSchema>;
