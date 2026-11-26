import { z } from "zod";

import { reportPathSchema } from "@/features/reports/schemas/reportSchema";
import { invokeCommand } from "@/shared/lib/tauri";
import {
  invoiceDetailSchema,
  invoiceSchema,
  type Invoice,
  type InvoiceDetail,
} from "../schemas/invoiceSchema";

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new Error(result.error.message);
  return result.data;
}

export async function listInvoices(): Promise<Invoice[]> {
  return z.array(invoiceSchema).parse(await call("list_invoices"));
}

export async function getInvoice(id: number): Promise<InvoiceDetail> {
  return invoiceDetailSchema.parse(await call("get_invoice", { id }));
}

export async function generateInvoicePdf(visitId: number): Promise<string> {
  return reportPathSchema.parse(await call("generate_invoice_pdf", { visitId }));
}
