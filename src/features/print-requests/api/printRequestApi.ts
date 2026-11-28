import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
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
