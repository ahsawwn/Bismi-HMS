import { z } from "zod";

export const updateInfoSchema = z.object({
  available: z.boolean(),
  currentVersion: z.string(),
  latestVersion: z.string().nullable(),
  notes: z.string().nullable(),
  pubDate: z.string().nullable(),
  lastChecked: z.string().nullable(),
});
export type UpdateInfo = z.infer<typeof updateInfoSchema>;

export const updateProgressSchema = z.object({
  downloaded: z.number(),
  total: z.number().nullable(),
});
export type UpdateProgress = z.infer<typeof updateProgressSchema>;
