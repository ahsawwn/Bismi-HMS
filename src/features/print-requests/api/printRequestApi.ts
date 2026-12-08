import { save } from "@tauri-apps/plugin-dialog";
import { z } from "zod";

import { ApiError, apiCall, apiDownload } from "@/shared/lib/api";
import { generateLabReport } from "@/shared/lib/labReport/print";
import { generatePrescription } from "@/shared/lib/prescription/print";
import { fileDocument } from "@/shared/lib/documents";
import { openHostPdf, openPdfBytes } from "@/shared/lib/pdf";
import { getServerUrl } from "@/shared/lib/serverConfig";
import { isTauri } from "@/shared/lib/tauri";
import { idSchema } from "@/shared/schemas/primitives";
import { downloadBlob } from "../lib/download";
import { fileRustBuild, libraryRef } from "../lib/libraryRef";
import {
  printRequestSchema,
  readyPrescriptionSchema,
  rejectPrintRequestSchema,
  requestPrintSchema,
  type PrintRequest,
  type ReadyPrescription,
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

/** Finished consults (no lab order still in the lab) whose prescription was never sent. */
export function listReadyPrescriptions(): Promise<ReadyPrescription[]> {
  return apiCall("GET", "/list_ready_prescriptions", undefined, z.array(readyPrescriptionSchema));
}

/**
 * The lab report or prescription drawn from its template, or null when Rust builds
 * the document: other kinds, the `printpdf` engine, and old whole-visit lab requests
 * without an order. The Rust routes refuse unreleased jobs, so this checks the live
 * status as well.
 */
async function templateReport(request: PrintRequest): Promise<Uint8Array | null> {
  const labOrderId = request.kind === "lab_report" ? request.labOrderId : null;
  if (labOrderId === null && request.kind !== "prescription") return null;
  const { status } = await pollPrintRequest(request.id);
  if (status !== "approved" && status !== "printed") {
    throw new ApiError("PRINT_REQUEST_NOT_APPROVED", "This print request is not ready for reception");
  }
  return labOrderId === null ? generatePrescription(request.visitId) : generateLabReport(labOrderId);
}

/**
 * Desktop opens the generated file; web/LAN clients download the same PDF from
 * the authenticated named route so a server-local path never leaves the host.
 */
export async function openPrintRequest(request: PrintRequest): Promise<void> {
  const parsed = idSchema.parse(request.id);
  const report = await templateReport(request);
  const doc = libraryRef(request);
  if (report) {
    await openPdfBytes(report, fileName(request), doc);
    return;
  }
  if (await isDesktopPrintAvailable()) {
    const path = await apiCall("POST", "/generate_print_request_pdf", { id: parsed }, z.string().min(1));
    await openHostPdf(path, doc);
    return;
  }
  const blob = await apiDownload(`/print-request/${parsed}/pdf`);
  fileDocument(blob, doc);
  await downloadBlob(blob, `print-request-${parsed}.pdf`);
}

/** Save a released A4 document: native dialog on desktop, browser download on LAN. */
export async function savePrintRequest(request: PrintRequest): Promise<void> {
  const id = idSchema.parse(request.id);
  if (await isDesktopPrintAvailable()) {
    const path = await save({ defaultPath: fileName(request), filters: PDF_FILTERS });
    if (!path) return;
    const report = await templateReport(request);
    const bytes = report ? Array.from(report) : undefined;
    await apiCall("POST", "/save_print_request_pdf", { id, path, bytes }, z.boolean());
    if (report) fileDocument(report, libraryRef(request));
    else fileRustBuild(id, libraryRef(request));
    return;
  }
  const report = await templateReport(request);
  const blob = report
    ? new Blob([new Uint8Array(report)], { type: "application/pdf" })
    : await apiDownload(`/print-request/${id}/pdf`);
  fileDocument(blob, libraryRef(request));
  await downloadBlob(blob, fileName(request));
}

/** Physical printing runs only through the desktop host, never through HTTP. */
export async function printPrintRequest(request: PrintRequest): Promise<void> {
  const id = idSchema.parse(request.id);
  if (!(await isDesktopPrintAvailable())) {
    throw new ApiError(
      "PRINT_DESKTOP_ONLY",
      "Direct printing is available only in the desktop app. Use Save PDF here."
    );
  }
  const report = await templateReport(request);
  await apiCall("POST", "/print_print_request_pdf", { id, bytes: report ? Array.from(report) : undefined }, z.boolean());
  if (report) fileDocument(report, libraryRef(request));
  else fileRustBuild(id, libraryRef(request));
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
