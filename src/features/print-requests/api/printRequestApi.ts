import { openPath } from "@tauri-apps/plugin-opener";
import { z } from "zod";

import { apiCall, apiDownload } from "@/shared/lib/api";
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
  if (isTauri() && (await getServerUrl()) === null) {
    const path = await apiCall("POST", "/generate_print_request_pdf", { id: parsed }, z.string().min(1));
    await openPath(path);
    return;
  }
  const blob = await apiDownload(`/print-request/${parsed}/pdf`);
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.target = "_blank";
  anchor.rel = "noopener,noreferrer";
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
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
