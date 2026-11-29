import { save } from "@tauri-apps/plugin-dialog";
import { openPath } from "@tauri-apps/plugin-opener";
import { z } from "zod";

import { ApiError, apiCall, apiDownload } from "@/shared/lib/api";
import { openPdfBlob } from "@/shared/lib/pdf";
import { isAndroidApp } from "@/shared/lib/platform";
import { getServerUrl } from "@/shared/lib/serverConfig";
import { isTauri } from "@/shared/lib/tauri";
import { idSchema } from "@/shared/schemas/primitives";
import {
  printRequestSchema,
  rejectPrintRequestSchema,
  requestPrintSchema,
  type PrintRequest,
  type RejectPrintRequestInput,
  type RequestPrintInput,
} from "../schemas/printRequestSchema";

const listSchema = z.array(printRequestSchema);
const PDF_FILTERS = [{ name: "PDF document", extensions: ["pdf"] }];

function fileName(request: PrintRequest): string {
  const prefix =
    request.kind === "lab_report"
      ? "lab-report"
      : request.kind === "prescription"
        ? "prescription"
        : request.kind;
  return `${prefix}-visit-${request.visitId}.pdf`;
}

/** Android has no blob downloads: the system viewer opens it and can save/share. */
async function downloadBlob(blob: Blob, name: string): Promise<void> {
  if (isAndroidApp()) {
    await openPdfBlob(blob, name);
    return;
  }
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = name;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

/** A LAN client receives PDF bytes but cannot drive the host's printer. */
export async function isDesktopPrintAvailable(): Promise<boolean> {
  return isTauri() && (await getServerUrl()) === null;
}

export function requestPrint(input: RequestPrintInput): Promise<PrintRequest> {
  return apiCall("POST", "/request_print", { input: requestPrintSchema.parse(input) }, printRequestSchema);
}

export function pollPrintRequest(id: number): Promise<PrintRequest> {
  return apiCall("GET", "/poll_print_request", { id }, printRequestSchema);
}

export function markPrinted(id: number): Promise<PrintRequest> {
  return apiCall("POST", "/mark_printed", { id }, printRequestSchema);
}

export function listPendingPrintRequests(): Promise<PrintRequest[]> {
  return apiCall("GET", "/list_pending_print_requests", undefined, listSchema);
}

export function listPrintInbox(): Promise<PrintRequest[]> {
  return apiCall("GET", "/list_print_inbox", undefined, listSchema);
}

/**
 * Desktop opens the generated file; web/LAN clients download the same PDF from
 * the authenticated named route so a server-local path never leaves the host.
 */
export async function openPrintRequest(id: number): Promise<void> {
  const parsed = idSchema.parse(id);
  if (await isDesktopPrintAvailable()) {
    const path = await apiCall("POST", "/generate_print_request_pdf", { id: parsed }, z.string().min(1));
    await openPath(path);
    return;
  }
  const blob = await apiDownload(`/print-request/${parsed}/pdf`);
  await downloadBlob(blob, `print-request-${parsed}.pdf`);
}

/** Save a released A4 document: native dialog on desktop, browser download on LAN. */
export async function savePrintRequest(request: PrintRequest): Promise<void> {
  const id = idSchema.parse(request.id);
  if (await isDesktopPrintAvailable()) {
    const path = await save({ defaultPath: fileName(request), filters: PDF_FILTERS });
    if (!path) return;
    await apiCall("POST", "/save_print_request_pdf", { id, path }, z.boolean());
    return;
  }
  const blob = await apiDownload(`/print-request/${id}/pdf`);
  await downloadBlob(blob, fileName(request));
}

/** Physical printing runs only through the desktop host, never through HTTP. */
export async function printPrintRequest(id: number): Promise<void> {
  const parsed = idSchema.parse(id);
  if (!(await isDesktopPrintAvailable())) {
    throw new ApiError(
      "PRINT_DESKTOP_ONLY",
      "Direct printing is available only in the desktop app. Use Save PDF here."
    );
  }
  await apiCall("POST", "/print_print_request_pdf", { id: parsed }, z.boolean());
}

export function approvePrintRequest(id: number): Promise<PrintRequest> {
  return apiCall("POST", "/approve_print_request", { id }, printRequestSchema);
}

export function rejectPrintRequest(id: number, input: RejectPrintRequestInput): Promise<PrintRequest> {
  return apiCall(
    "POST",
    "/reject_print_request",
    { id, input: rejectPrintRequestSchema.parse(input) },
    printRequestSchema,
  );
}
