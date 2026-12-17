import type { Template } from "@pdfme/common";

import type { PdfTemplate } from "../schemas/pdfTemplateSchema";

export type PaperPreset = "a4" | "a5" | "letter";

export const PAPER_PRESETS: Record<PaperPreset, { width: number; height: number }> = {
  a4: { width: 210, height: 297 },
  a5: { width: 148, height: 210 },
  letter: { width: 216, height: 279 },
};

export const HIDDEN_TEMPLATE_KINDS = ["token_80mm", "invoice_80mm"] as const;

/** Update the blank page size without discarding a custom PDF base. */
export function withPaperSize(
  template: Template,
  size: { width: number; height: number },
): Template {
  if (typeof template.basePdf !== "object" || !("width" in template.basePdf)) {
    return template;
  }
  return {
    ...template,
    basePdf: { ...template.basePdf, width: size.width, height: size.height },
  };
}

export function paperLabel(width: number, height: number): string {
  const preset = paperPresetFor(width, height);
  return preset ? preset.toUpperCase() : `${width} × ${height} mm`;
}

export function paperPresetFor(width: number, height: number): PaperPreset | undefined {
  return (Object.keys(PAPER_PRESETS) as PaperPreset[]).find((key) => {
    const size = PAPER_PRESETS[key];
    return size.width === width && size.height === height;
  });
}

/**
 * The paper size the kind's own built-in template actually uses. `PAPER_PRESETS`
 * only has A4/A5/Letter, so an 80mm kind (e.g. `iv_order_80mm`,
 * `walkin_lab_receipt_80mm`) has no matching preset and must fall back to this
 * instead of silently defaulting to A4 — see Finding 7.
 */
export function builtinSizeFor(
  templates: PdfTemplate[] | undefined,
  kind: string,
): { width: number; height: number } | undefined {
  const builtin = (templates ?? []).find((t) => t.kind === kind && t.isBuiltin);
  return builtin ? { width: builtin.paperWidthMm, height: builtin.paperHeightMm } : undefined;
}
