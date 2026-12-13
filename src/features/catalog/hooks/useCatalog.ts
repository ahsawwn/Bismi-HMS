import { keepPreviousData, useMutation, useQuery } from "@tanstack/react-query";
import { useEffect, useState } from "react";

import {
  getSuggestions,
  recordDrugPick,
  recordNamePick,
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

/** 1+ characters triggers a search — instant on a warm cache, debounced 250ms on a cold one. */
export function useDrugSearch(query: string) {
  const q = useDebounced(query.trim());
  return useQuery({
    queryKey: ["catalog", "drugs", q],
    queryFn: () => searchDrugs(q),
    enabled: q.length >= 1,
    staleTime: 60_000,
    placeholderData: keepPreviousData,
  });
}

export function useNameSuggestions(query: string, gender: string | null) {
  const q = useDebounced(query.trim());
  const lastWord = q.split(/\s+/).pop() ?? "";
  return useQuery({
    queryKey: ["catalog", "names", lastWord, gender],
    queryFn: () => searchNameSuggestions(lastWord, gender),
    enabled: lastWord.length >= 1,
    staleTime: 5 * 60_000,
    placeholderData: keepPreviousData,
  });
}

/** Counting picks is best effort: a failure must never interrupt the consult. */
export function useRecordSuggestionPick() {
  return useMutation({ mutationFn: recordSuggestionPick, onError: (error) => console.warn(error) });
}

export function useRecordDrugPick() {
  return useMutation({
    mutationFn: ({ id, query }: { id: number; query?: string }) => recordDrugPick(id, query),
    onError: (error) => console.warn(error),
  });
}

export function useRecordNamePick() {
  return useMutation({
    mutationFn: ({ id, query }: { id: number; query?: string }) => recordNamePick(id, query),
    onError: (error) => console.warn(error),
  });
}
