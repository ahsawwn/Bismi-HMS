import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import { searchResultSchema, type SearchResult } from "../schemas/searchSchema";

export function globalSearch(query: string): Promise<SearchResult[]> {
  return apiCall("GET", "/global_search", { query }, z.array(searchResultSchema));
}
