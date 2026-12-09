import { z } from "zod";

import { apiCall, usesHttpTransport } from "./api";
import { httpUpload } from "./httpUpload";
import { queryClient } from "./queryClient";

/**
 * Every generated patient PDF is also filed in the patient's document library
 * (`documents/patients/{id}/` on the host, `saved_documents` in the database).
 * The server works out the patient and visit from the reference.
 */
export const DOCUMENT_KINDS = [
  "prescription", "lab_report", "invoice_a4", "invoice_a4_half", "invoice_80mm", "token",
  "iv_slip", "us_report", "operative_notes", "surgical_checklist", "ot_booking",
  "transfusion", "cross_match", "blood_issue", "patient_statement", "patient_summary",
  "visit_packet", "walkin_lab_receipt",
] as const;
export type DocumentKind = (typeof DOCUMENT_KINDS)[number];

export type DocumentRefTable =
  | "visit" | "patient" | "lab_order" | "surgery" | "ultrasound_report" | "blood_request" | "transfusion";

export type DocumentRef = { kind: DocumentKind; refTable: DocumentRefTable; refId: number };

/** Bytes rendered or downloaded here, or a PDF path the desktop host wrote. */
export type DocumentSource = Uint8Array | Blob | string;

const pathSchema = z.string().min(1);

async function save(source: DocumentSource, doc: DocumentRef): Promise<string> {
  const input = { kind: doc.kind, refTable: doc.refTable, refId: doc.refId };
  if (typeof source === "string") {
    return apiCall("POST", "/save_generated_pdf_file", { path: source, input }, pathSchema);
  }
  const bytes = source instanceof Blob ? new Uint8Array(await source.arrayBuffer()) : source;
  if (!(await usesHttpTransport())) {
    return apiCall("POST", "/save_generated_pdf", { bytes: Array.from(bytes), input }, pathSchema);
  }
  const query = new URLSearchParams({ kind: doc.kind, refTable: doc.refTable, refId: String(doc.refId) });
  const result = await httpUpload(`/documents/save?${query.toString()}`, bytes);
  if (!result.ok) throw new Error(result.error.message);
  return pathSchema.parse(result.data);
}

/**
 * Files a generated PDF in the background. Filing never blocks or fails the
 * print: a problem (disk full, walk-in visit with no patient record) is only
 * logged. Pass no `doc` for PDFs that belong to no patient.
 */
export function fileDocument(source: DocumentSource, doc: DocumentRef | undefined): void {
  if (!doc) return;
  void save(source, doc)
    .then(() => queryClient.invalidateQueries({ queryKey: ["documents"] }))
    .catch((error: unknown) => {
      console.warn(`Could not file ${doc.kind} for ${doc.refTable} ${doc.refId}`, error);
    });
}
