import { keepPreviousData, useMutation, useQuery } from "@tanstack/react-query";
import { useEffect, useState } from "react";

import {
  getSuggestions,
  recordDrugPick,
  recordSuggestionPick,
  searchDrugs,
  searchNameSuggestions,
  type SuggestionCategory,
} from "../api/catalogApi";

/** The value once it has stopped changing for `ms`. */
export function useDebounced<T>(value: T, ms = 250): T {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    const timer = window.setTimeout(() => setSettled(value), ms);
    return () => window.clearTimeout(timer);
  }, [value, ms]);
  return settled;
}

export function useSuggestions(category: SuggestionCategory, query: string, enabled: boolean) {
  const q = useDebounced(query.trim());
  return useQuery({
    queryKey: ["catalog", "suggestions", category, q],
    queryFn: () => getSuggestions(category, q),
    enabled,
    staleTime: 60_000,
    placeholderData: keepPreviousData,
  });
}

export function useDrugSearch(query: string) {
  const q = useDebounced(query.trim());
  return useQuery({
    queryKey: ["catalog", "drugs", q],
    queryFn: () => searchDrugs(q),
    enabled: q.length >= 2,
    staleTime: 60_000,
  });
}

export function useNameSuggestions(query: string, gender: string | null) {
  const q = useDebounced(query.trim());
  const lastWord = q.split(/\s+/).pop() ?? "";
  return useQuery({
    queryKey: ["catalog", "names", q, gender],
    queryFn: () => searchNameSuggestions(q, gender),
    enabled: lastWord.length >= 2,
    staleTime: 5 * 60_000,
  });
}

/** Counting picks is best effort: a failure must never interrupt the consult. */
export function useRecordSuggestionPick() {
  return useMutation({ mutationFn: recordSuggestionPick, onError: (error) => console.warn(error) });
}

export function useRecordDrugPick() {
  return useMutation({ mutationFn: recordDrugPick, onError: (error) => console.warn(error) });
}
