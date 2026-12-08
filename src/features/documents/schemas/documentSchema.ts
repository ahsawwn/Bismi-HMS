import { z } from "zod";

/** One filed PDF. `createdAt` is a UTC stamp; `filePath` is relative to documents/patients/. */
export const savedDocumentSchema = z.object({
  id: z.number().int().positive(),
  patientId: z.number().int().positive(),
  visitId: z.number().int().positive().nullable(),
  kind: z.string().min(1),
  refTable: z.string().nullable(),
  refId: z.number().int().nullable(),
  filePath: z.string().min(1),
  fileName: z.string().min(1),
  sizeBytes: z.number().int().nonnegative(),
  createdAt: z.string().min(1),
  createdByName: z.string().nullable(),
});

export type SavedDocument = z.infer<typeof savedDocumentSchema>;
