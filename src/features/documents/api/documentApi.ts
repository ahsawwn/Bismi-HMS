import { openPath } from "@tauri-apps/plugin-opener";
import { z } from "zod";

import { apiCall, apiDownload, usesHttpTransport } from "@/shared/lib/api";
import { openPdfBlob } from "@/shared/lib/pdf";
import { savedDocumentSchema, type SavedDocument } from "../schemas/documentSchema";

const listSchema = z.array(savedDocumentSchema);

export const listPatientDocuments = (patientId: number) =>
  apiCall("GET", "/list_patient_documents", { patientId }, listSchema);

export const listVisitDocuments = (visitId: number) =>
  apiCall("GET", "/list_visit_documents", { visitId }, listSchema);

/** Admin cleanup: the file and its row go together. */
export const deleteDocument = (documentId: number) =>
  apiCall("POST", "/delete_document", { documentId }, z.null());

/** The desktop host opens the stored file; LAN clients download the same bytes. */
export async function openDocument(doc: SavedDocument): Promise<void> {
  if (!(await usesHttpTransport())) {
    await openPath(await apiCall("GET", "/get_document_path", { documentId: doc.id }, z.string().min(1)));
    return;
  }
  await openPdfBlob(await apiDownload(`/documents/${doc.id}/download`), doc.fileName);
}
