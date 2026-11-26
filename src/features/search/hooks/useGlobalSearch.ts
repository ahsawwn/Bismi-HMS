import { useQuery } from "@tanstack/react-query";

import { globalSearch } from "../api/searchApi";

export function useGlobalSearch(query: string) {
  const term = query.trim();
  return useQuery({
    queryKey: ["global-search", term],
    queryFn: () => globalSearch(term),
    enabled: term.length >= 2,
    staleTime: 30_000,
  });
}
