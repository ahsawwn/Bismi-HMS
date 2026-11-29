import { openPath } from "@tauri-apps/plugin-opener";
import { z } from "zod";

import { apiCall, apiDownload } from "@/shared/lib/api";
import { withPrintFallback } from "./printFallback";
import { renderPdf } from "@/shared/lib/pdf";
import { getServerUrl } from "@/shared/lib/serverConfig";
import { isTauri } from "@/shared/lib/tauri";
import { idSchema } from "@/shared/schemas/primitives";

export type ThermalKind = "token" | "invoice";

const pathSchema = z.string().min(1);

function openBlob(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.target = "_blank";
  anchor.rel = "noopener,noreferrer";
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

/**
 * Desktop opens the host-generated PDF for manual printing. Phone/LAN clients
 * receive the same bytes from an authenticated named route.
 */
export async function openThermalDocument(
  visitId: number,
  kind: ThermalKind,
): Promise<void> {
  const id = idSchema.parse(visitId);
  await renderPdf(kind === "token" ? "token_80mm" : "invoice_80mm", { visitId: id }, async () => {
    if (isTauri() && (await getServerUrl()) === null) {
      const command = kind === "token" ? "/generate_token_slip" : "/generate_invoice_receipt";
      const path = await apiCall("POST", command, { visitId: id }, pathSchema);
      await openPath(path);
      await apiCall("POST", "/mark_thermal_printed", { visitId: id, kind }, z.boolean());
      return;
    }
    const blob = await apiDownload(`/thermal/${kind}/${id}`);
    openBlob(blob, `${kind}-${id}.pdf`);
  });
}

/**
 * A failed direct print opens the generated PDF for manual printing without
 * marking it as printed; only a successful print changes the printed flag.
 */
async function openGeneratedPdf(
  command: string,
  body: Record<string, unknown>,
): Promise<void> {
  const path = await apiCall("POST", command, body, pathSchema);
  await openPath(path);
}

/**
 * Physical printing is desktop-only. A local Tauri host sends a raw ESC/POS
 * receipt straight to the default printer; a LAN phone downloads the PDF.
 */
export async function printThermalDocument(
  visitId: number,
  kind: ThermalKind,
): Promise<void> {
  const id = idSchema.parse(visitId);
  if (isTauri() && (await getServerUrl()) === null) {
    const token = kind === "token";
    await withPrintFallback(
      () =>
        apiCall(
          "POST",
          token ? "/print_token_slip" : "/print_invoice_receipt",
          { visitId: id },
          z.boolean(),
        ),
      () =>
        openGeneratedPdf(
          token ? "/generate_token_slip" : "/generate_invoice_receipt",
          { visitId: id },
        ),
    );
    return;
  }
  await openThermalDocument(id, kind);
}

export type InvoiceFormat = "80mm" | "half-a4";

const invoiceFormatSchema = z.enum(["80mm", "half-a4"]);

/** Send an invoice to the host printer with a per-invoice paper override. */
export async function printInvoiceDocument(
  visitId: number,
  format?: InvoiceFormat,
): Promise<void> {
  const id = idSchema.parse(visitId);
  const paper = invoiceFormatSchema.parse(format ?? "80mm");
  if (isTauri() && (await getServerUrl()) === null) {
    await withPrintFallback(
      () =>
        apiCall(
          "POST",
          "/print_invoice_document",
          { visitId: id, format: paper },
          z.boolean(),
        ),
      () => openGeneratedPdf("/generate_invoice_document", { visitId: id, format: paper }),
    );
    return;
  }
  const blob = await apiDownload(`/invoice/${id}/document/${paper}`);
  openBlob(blob, `invoice-${id}-${paper}.pdf`);
}

/** Desktop save/open helper; web clients get the same bytes to download. */
export async function openInvoiceDocument(
  visitId: number,
  format?: InvoiceFormat,
): Promise<void> {
  const id = idSchema.parse(visitId);
  const paper = invoiceFormatSchema.parse(format ?? "80mm");
  await renderPdf(paper === "80mm" ? "invoice_80mm" : "invoice_a4_half", { visitId: id }, async () => {
    if (isTauri() && (await getServerUrl()) === null) {
      const path = await apiCall(
        "POST",
        "/generate_invoice_document",
        { visitId: id, format: paper },
        pathSchema,
      );
      await openPath(path);
      await apiCall("POST", "/mark_thermal_printed", { visitId: id, kind: "invoice" }, z.boolean());
      return;
    }
    await printInvoiceDocument(id, paper);
  });
}
