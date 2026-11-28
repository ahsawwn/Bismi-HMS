import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  getPdfTemplate,
  listPdfEngines,
  listPdfTemplates,
  resetPdfTemplate,
  savePdfTemplate,
  setPdfEngine,
} from "../api/pdfTemplateApi";
import type { SavePdfTemplateInput } from "../schemas/pdfTemplateSchema";

const KEY = ["pdf-templates"] as const;

export function usePdfTemplates() {
  return useQuery({ queryKey: KEY, queryFn: listPdfTemplates });
}

export function usePdfTemplate(kind: string | undefined) {
  return useQuery({
    queryKey: [...KEY, kind],
    queryFn: () => getPdfTemplate(kind ?? ""),
    enabled: Boolean(kind),
  });
}

function useInvalidate() {
  const client = useQueryClient();
  return () => client.invalidateQueries({ queryKey: KEY });
}

const ENGINE_KEY = ["pdf-engines"] as const;

export function usePdfEngines() {
  return useQuery({ queryKey: ENGINE_KEY, queryFn: listPdfEngines });
}

export function useSetPdfEngine() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ kind, engine }: { kind: string; engine: string }) =>
      setPdfEngine(kind, engine),
    onSuccess: () => client.invalidateQueries({ queryKey: ENGINE_KEY }),
  });
}

export function useSavePdfTemplate(kind: string) {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: (input: SavePdfTemplateInput) => savePdfTemplate(kind, input),
    onSuccess: invalidate,
  });
}

export function useResetPdfTemplate() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: resetPdfTemplate,
    onSuccess: invalidate,
  });
}
