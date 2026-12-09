import type { Schema, Template } from "@pdfme/common";

/**
 * Developer credit, injected at render time so no template JSON carries it.
 * The server decides the text (settings `branding.*`) and returns null for
 * clinical/legal kinds, so a null credit leaves the template untouched.
 */
export const CREDIT_COLOR = "#9CA3AF";
const CREDIT_NAME = "__developerCredit";

type Paper = { width: number; height: number };

function paperOf(template: Template): Paper | null {
  const base = template.basePdf as unknown;
  if (base && typeof base === "object" && "width" in base && "height" in base) {
    const { width, height } = base as Paper;
    return { width, height };
  }
  return null;
}

function creditSchema(text: string, x: number, y: number, width: number, height: number, size: number): Schema {
  return {
    name: CREDIT_NAME,
    type: "text",
    content: text,
    readOnly: true,
    position: { x, y },
    width,
    height,
    fontSize: size,
    fontName: "SourceSans",
    alignment: "center",
    verticalAlignment: "bottom",
    fontColor: CREDIT_COLOR,
    characterSpacing: 0.1,
    lineHeight: 1,
  } as Schema;
}

/** Lowest bottom edge of anything already on a page (mm from the top). */
function lowestEdge(page: Schema[]): number {
  return page.reduce((lowest, s) => Math.max(lowest, s.position.y + (s.height ?? 0)), 0);
}

/**
 * Returns a deep copy with the credit added; the input is never mutated (it may
 * come from a cache). A4 (≥ 200 mm): every page, 7 pt, 6 mm from the bottom,
 * under the page number — 6 pt at 3 mm when something already sits that low.
 * 80 mm thermal: the page grows 4 mm and the credit (6 pt) takes the new strip,
 * so it never covers content and the width stays 80 mm.
 */
export function withDeveloperCredit(template: Template, credit: string | null | undefined): Template {
  const text = credit?.trim();
  const paper = paperOf(template);
  if (!text || !paper) return template;
  const copy = structuredClone(template);
  const schemas = copy.schemas as unknown as Schema[][];

  if (paper.width < 100) {
    const height = paper.height + 4;
    (copy.basePdf as unknown as Paper).height = height;
    const page = schemas[schemas.length - 1] ?? [];
    page.push(creditSchema(text, 3, height - 3.5, paper.width - 6, 3, 6));
    return copy;
  }

  for (const page of schemas) {
    const crowded = lowestEdge(page) > paper.height - 6;
    const y = crowded ? paper.height - 3.5 : paper.height - 6.5;
    const height = crowded ? 3 : 4;
    page.push(creditSchema(text, 15, y, paper.width - 30, height, crowded ? 6 : 7));
  }
  return copy;
}
