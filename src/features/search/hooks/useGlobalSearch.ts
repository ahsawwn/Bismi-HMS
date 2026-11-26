import { useQuery } from "@tanstack/react-query";

import { globalSearch } from "../api/searchApi";

export const searchKeys = {
  all: ["global-search"] as const,
  term: (value: string) => [...searchKeys.all, value.trim()] as const,
};

export function useGlobalSearch(query: string) {
  const term = query.trim();
  return useQuery({
    queryKey: searchKeys.term(term),
    queryFn: () => globalSearch(term),
    enabled: term.length >= 2,
    staleTime: 30_000,
  });
}
