import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import { searchResultSchema, type SearchResult } from "../schemas/searchSchema";

export async function globalSearch(query: string): Promise<SearchResult[]> {
  const result = await invokeCommand<unknown>("global_search", { query });
  if (!result.ok) throw new Error(result.error.message);
  return z.array(searchResultSchema).parse(result.data);
}
