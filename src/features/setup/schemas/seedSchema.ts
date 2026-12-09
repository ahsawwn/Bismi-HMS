import { z } from "zod";

import { idSchema } from "@/shared/schemas/primitives";

export const staffCredentialSchema = z.object({
  username: z.string().min(1),
  displayName: z.string().min(1),
  role: z.string().min(1),
  defaultPassword: z.string().min(1),
});
export type StaffCredential = z.infer<typeof staffCredentialSchema>;

export const seedSummarySchema = z.object({
  adminUsername: z.string().min(1),
  staffCreated: z.array(staffCredentialSchema),
  doctorsCreated: z.array(staffCredentialSchema),
  wardsCreated: z.array(z.object({ id: idSchema, name: z.string(), bedCount: z.number().int() })),
  totalBeds: z.number().int(),
});
export type SeedSummary = z.infer<typeof seedSummarySchema>;

const previewItemSchema = z.object({ name: z.string(), detail: z.string() });
export type SeedPreviewItem = z.infer<typeof previewItemSchema>;

export const seedStatusSchema = z.object({
  loaded: z.boolean(),
  loadedAt: z.string().nullable(),
  canLoad: z.boolean(),
  preview: z.object({
    doctors: z.array(previewItemSchema),
    staff: z.array(previewItemSchema),
    wards: z.array(previewItemSchema),
    totalBeds: z.number().int(),
    defaultPassword: z.string(),
  }),
});
export type SeedStatus = z.infer<typeof seedStatusSchema>;
