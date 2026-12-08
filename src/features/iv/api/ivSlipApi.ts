import { z } from "zod";

import { withPrintFallback } from "@/features/reception/api/printFallback";
import { apiCall, apiDownload } from "@/shared/lib/api";
import { openHostPdf, openPdfBlob, renderAndSavePdf } from "@/shared/lib/pdf";
import { getServerUrl } from "@/shared/lib/serverConfig";
import { isTauri } from "@/shared/lib/tauri";
import { idSchema } from "@/shared/schemas/primitives";
import { ivSlipInput } from "../lib/ivSlipInput";
import { ivSlipSchema, type IvSlip } from "../schemas/ivSlipSchema";

const pathSchema = z.string().min(1);

export function getIvSlipData(visitId: number): Promise<IvSlip> {
  return apiCall("GET", "/get_iv_slip_data", { visitId: idSchema.parse(visitId) }, ivSlipSchema);
}

async function isDesktopHost(): Promise<boolean> {
  return isTauri() && (await getServerUrl()) === null;
}

/** Opens the slip as a PDF: the pdfme template once flipped, else the Rust 80mm builder. */
export async function openIvSlip(visitId: number): Promise<void> {
  const id = idSchema.parse(visitId);
  const slip = await getIvSlipData(id);
  const doc = { kind: "iv_slip", refTable: "visit", refId: id } as const;
  await renderAndSavePdf("iv_order_80mm", ivSlipInput(slip), doc, async () => {
    if (await isDesktopHost()) {
      await openHostPdf(await apiCall("POST", "/generate_iv_slip_pdf", { visitId: id }, pathSchema), doc);
      return;
    }
    await openPdfBlob(await apiDownload(`/thermal/iv/${id}`), `iv-slip-${id}.pdf`, doc);
  });
}

/**
 * The desktop host prints straight to the 80mm thermal printer (the same one as
 * token slips); a printer problem opens the PDF instead. LAN clients get the PDF.
 */
export async function printIvSlip(visitId: number): Promise<void> {
  const id = idSchema.parse(visitId);
  if (!(await isDesktopHost())) {
    await openIvSlip(id);
    return;
  }
  await withPrintFallback(
    () => apiCall("POST", "/print_iv_slip", { visitId: id }, z.boolean()),
    () => openIvSlip(id),
  );
}
