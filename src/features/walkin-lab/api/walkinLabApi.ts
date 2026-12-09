import { z } from "zod";

import { withPrintFallback } from "@/features/reception/api/printFallback";
import { apiCall, apiDownload } from "@/shared/lib/api";
import { openHostPdf, openPdfBlob, renderAndSavePdf } from "@/shared/lib/pdf";
import { getServerUrl } from "@/shared/lib/serverConfig";
import { isTauri } from "@/shared/lib/tauri";
import { idSchema } from "@/shared/schemas/primitives";
import { walkinReceiptInput } from "../lib/walkinReceiptInput";
import {
  createWalkinLabSchema,
  turnaroundSettingsSchema,
  walkinLabResultSchema,
  walkinReceiptSchema,
  type CreateWalkinLabInput,
  type TurnaroundSettings,
  type WalkinLabResult,
  type WalkinReceipt,
} from "../schemas/walkinLabSchema";

const pathSchema = z.string().min(1);

/** Patient, visit (no doctor, no token), lab order, payment and reporting time in one step. */
export function createWalkinLab(input: CreateWalkinLabInput): Promise<WalkinLabResult> {
  return apiCall(
    "POST",
    "/create_walkin_lab_visit",
    { input: createWalkinLabSchema.parse(input) },
    walkinLabResultSchema,
  );
}

export function getWalkinReceipt(visitId: number): Promise<WalkinReceipt> {
  return apiCall("GET", "/get_walkin_lab_receipt_data", { visitId: idSchema.parse(visitId) }, walkinReceiptSchema);
}

async function isDesktopHost(): Promise<boolean> {
  return isTauri() && (await getServerUrl()) === null;
}

/** Opens the 80mm slip as a PDF (pdfme once flipped, else the Rust builder) and files it. */
export async function openWalkinReceipt(visitId: number): Promise<void> {
  const id = idSchema.parse(visitId);
  const receipt = await getWalkinReceipt(id);
  const doc = { kind: "walkin_lab_receipt", refTable: "visit", refId: id } as const;
  await renderAndSavePdf("walkin_lab_receipt_80mm", walkinReceiptInput(receipt), doc, async () => {
    if (await isDesktopHost()) {
      await openHostPdf(await apiCall("POST", "/generate_walkin_lab_receipt_pdf", { visitId: id }, pathSchema), doc);
      return;
    }
    await openPdfBlob(await apiDownload(`/walkin-lab/${id}/receipt-pdf`), `walkin-lab-${id}.pdf`, doc);
  });
}

/** Desktop host: ESC/POS to the token-slip printer, PDF if it fails. LAN desks get the PDF. */
export async function printWalkinReceipt(visitId: number): Promise<void> {
  const id = idSchema.parse(visitId);
  if (!(await isDesktopHost())) {
    await openWalkinReceipt(id);
    return;
  }
  await withPrintFallback(
    () => apiCall("POST", "/print_walkin_lab_receipt", { visitId: id }, z.boolean()),
    () => openWalkinReceipt(id),
  );
}

export function getTurnaroundSettings(): Promise<TurnaroundSettings> {
  return apiCall("GET", "/get_lab_turnaround_settings", {}, turnaroundSettingsSchema);
}

export function saveTurnaroundSettings(input: TurnaroundSettings): Promise<TurnaroundSettings> {
  return apiCall(
    "POST",
    "/save_lab_turnaround_settings",
    { input: turnaroundSettingsSchema.parse(input) },
    turnaroundSettingsSchema,
  );
}
