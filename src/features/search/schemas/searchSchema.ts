import { z } from "zod";

export const searchKindSchema = z.enum([
  "patient",
  "visit",
  "doctor",
  "lab_test",
  "pharmacy_item",
]);
export type SearchKind = z.infer<typeof searchKindSchema>;

export const searchResultSchema = z.object({
  id: z.string(),
  kind: searchKindSchema,
  title: z.string(),
  subtitle: z.string().nullable(),
  route: z.string().startsWith("/"),
});
export type SearchResult = z.infer<typeof searchResultSchema>;
