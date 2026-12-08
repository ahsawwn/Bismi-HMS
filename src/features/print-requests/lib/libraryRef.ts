import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import { fileDocument, type DocumentRef } from "@/shared/lib/documents";
import type { PrintRequest } from "../schemas/printRequestSchema";

/** Where a released print lands in the patient's document library. */
export function libraryRef(request: PrintRequest): DocumentRef | undefined {
  if (request.kind === "prescription") return { kind: "prescription", refTable: "visit", refId: request.visitId };
  if (request.kind !== "lab_report") return undefined;
  return request.labOrderId === null
    ? { kind: "lab_report", refTable: "visit", refId: request.visitId }
    : { kind: "lab_report", refTable: "lab_order", refId: request.labOrderId };
}

/**
 * Files a Rust-built print the desk sent straight to a printer or a chosen
 * path: the builder runs once more in the background, read-only.
 */
export function fileRustBuild(id: number, doc: DocumentRef | undefined): void {
  if (!doc) return;
  void apiCall("POST", "/generate_print_request_pdf", { id }, z.string().min(1))
    .then((path) => fileDocument(path, doc))
    .catch((error: unknown) => console.warn("Could not file print request", error));
}
