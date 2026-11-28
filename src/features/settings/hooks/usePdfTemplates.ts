import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  getPdfTemplate,
  listPdfTemplates,
  resetPdfTemplate,
  savePdfTemplate,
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
