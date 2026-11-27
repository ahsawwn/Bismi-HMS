import { z } from "zod";

import { reportPathSchema } from "@/features/reports/schemas/reportSchema";
import { apiCall } from "@/shared/lib/api";
import {
  invoiceDetailSchema,
  invoiceSchema,
  type Invoice,
  type InvoiceDetail,
} from "../schemas/invoiceSchema";

export function listInvoices(): Promise<Invoice[]> {
  return apiCall("GET", "/list_invoices", undefined, z.array(invoiceSchema));
}

export function getInvoice(id: number): Promise<InvoiceDetail> {
  return apiCall("GET", "/get_invoice", { id }, invoiceDetailSchema);
}

export function generateInvoicePdf(visitId: number): Promise<string> {
  return apiCall("POST", "/generate_invoice_pdf", { visitId }, reportPathSchema);
}
