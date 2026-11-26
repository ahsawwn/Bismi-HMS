import { z } from "zod";

import {
  visitDetailSchema,
  visitSchema,
} from "@/features/visits/schemas/visitSchema";

export const invoiceSchema = visitSchema.extend({
  invoiceNumber: z.string().min(1),
  invoiceGeneratedAt: z.string().min(1),
});

export const invoiceDetailSchema = visitDetailSchema.extend({
  invoiceNumber: z.string().min(1),
  invoiceGeneratedAt: z.string().min(1),
});

export type Invoice = z.infer<typeof invoiceSchema>;
export type InvoiceDetail = z.infer<typeof invoiceDetailSchema>;
