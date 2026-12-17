import { useMutation } from "@tanstack/react-query";
import type { Template } from "@pdfme/common";

import { generatePdfBytes, previewPdfBytes } from "@/shared/lib/pdf";
import { getActiveTemplate } from "../api/pdfTemplateApi";

const SAMPLE_KINDS = ["prescription_a4", "token_80mm"] as const;

/** Renders the prescription (A4) and token (80mm) templates with their sample data and `credit`. */
export function useCreditSamples() {
  return useMutation({
    mutationFn: async (credit: string | null) => {
      for (const kind of SAMPLE_KINDS) {
        const saved = await getActiveTemplate(kind);
        const template = JSON.parse(saved.templateJson) as Template;
        const sample = ((template.sampledata ?? []) as Record<string, unknown>[])[0] ?? {};
        const bytes = await generatePdfBytes(template, sample, credit);
        await previewPdfBytes(bytes, `${kind}-credit-sample.pdf`);
      }
    },
  });
}
