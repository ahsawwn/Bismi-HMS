import { z } from "zod";

import { apiCall } from "@/shared/lib/api";

export const SUGGESTION_CATEGORIES = ["complaint", "examination", "diagnosis", "advice", "followup_note"] as const;
export type SuggestionCategory = (typeof SUGGESTION_CATEGORIES)[number];

export const suggestionSchema = z.object({
  id: z.number(),
  category: z.enum(SUGGESTION_CATEGORIES),
  text: z.string(),
  specialty: z.string().nullable(),
  frequency: z.number(),
  createdAt: z.string(),
  active: z.boolean(),
});
export type Suggestion = z.infer<typeof suggestionSchema>;

export const drugOptionSchema = z.object({
  id: z.number(),
  name: z.string(),
  genericName: z.string().nullable(),
  form: z.string().nullable(),
  strength: z.string().nullable(),
  defaultDosage: z.string().nullable(),
  defaultFrequency: z.string().nullable(),
  defaultDurationDays: z.number().nullable(),
  defaultInstructions: z.string().nullable(),
  pregnancySafe: z.string(),
  isPreferred: z.boolean(),
  useCount: z.number(),
});
export type DrugOption = z.infer<typeof drugOptionSchema>;

export const nameSuggestionSchema = z.object({
  id: z.number(),
  name: z.string(),
  gender: z.string().nullable(),
  nameType: z.string().nullable(),
  frequency: z.number(),
});
export type NameSuggestion = z.infer<typeof nameSuggestionSchema>;

export function getSuggestions(category: SuggestionCategory, q: string, limit = 6): Promise<Suggestion[]> {
  return apiCall("GET", "/get_suggestions", { category, q, limit }, z.array(suggestionSchema));
}

export function createSuggestion(category: SuggestionCategory, text: string): Promise<Suggestion> {
  return apiCall("POST", "/create_suggestion", { category, text }, suggestionSchema);
}

export function recordSuggestionPick(id: number): Promise<number> {
  return apiCall("POST", "/record_suggestion_pick", { id }, z.number());
}

export function searchDrugs(q: string, limit = 8): Promise<DrugOption[]> {
  return apiCall("GET", "/search_drugs", { q, limit }, z.array(drugOptionSchema));
}

export function recordDrugPick(id: number): Promise<number> {
  return apiCall("POST", "/record_drug_pick", { id }, z.number());
}

export function searchNameSuggestions(q: string, gender: string | null, limit = 6): Promise<NameSuggestion[]> {
  return apiCall("GET", "/search_name_suggestions", { q, gender: gender ?? undefined, limit }, z.array(nameSuggestionSchema));
}
