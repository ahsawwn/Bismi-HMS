import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createTemplate,
  deleteTemplate,
  duplicateTemplate,
  getTemplate,
  importTemplateJson,
  listPdfEngines,
  listTemplates,
  reloadBuiltinTemplates,
  resetTemplateToBuiltin,
  setActiveTemplate,
  setPdfEngine,
  updateTemplate,
} from "../api/pdfTemplateApi";
import type {
  CreatePdfTemplateInput,
  DuplicatePdfTemplateInput,
  SavePdfTemplateInput,
} from "../schemas/pdfTemplateSchema";

const KEY = ["pdf-templates"] as const;

export function useTemplates() {
  return useQuery({ queryKey: KEY, queryFn: listTemplates });
}

export function useTemplate(id: number | undefined) {
  return useQuery({
    queryKey: [...KEY, id],
    queryFn: () => getTemplate(id as number),
    enabled: typeof id === "number",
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

export function useCreateTemplate() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: (input: CreatePdfTemplateInput) => createTemplate(input),
    onSuccess: invalidate,
  });
}

export function useUpdateTemplate() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: SavePdfTemplateInput }) =>
      updateTemplate(id, input),
    onSuccess: invalidate,
  });
}

export function useDuplicateTemplate() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: DuplicatePdfTemplateInput }) =>
      duplicateTemplate(id, input),
    onSuccess: invalidate,
  });
}

export function useDeleteTemplate() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: (id: number) => deleteTemplate(id),
    onSuccess: invalidate,
  });
}

export function useSetActiveTemplate() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: (id: number) => setActiveTemplate(id),
    onSuccess: invalidate,
  });
}

export function useResetTemplateToBuiltin() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: (id: number) => resetTemplateToBuiltin(id),
    onSuccess: invalidate,
  });
}

export function useImportTemplateJson() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: (input: CreatePdfTemplateInput) => importTemplateJson(input),
    onSuccess: invalidate,
  });
}

export function useReloadBuiltinTemplates() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: () => reloadBuiltinTemplates(),
    onSuccess: invalidate,
  });
}
