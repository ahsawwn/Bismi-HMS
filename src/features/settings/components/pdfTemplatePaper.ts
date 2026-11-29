import type { Template } from "@pdfme/common";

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
