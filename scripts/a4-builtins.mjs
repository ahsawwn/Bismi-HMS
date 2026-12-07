// Building blocks for the flat pdfme templates (fields printed where they sit),
// following docs/pdf-design-system.md: Source Sans 3, 55 mm letterhead reserve,
// no hospital header, "Page X of Y" only, signature block bottom right.
// Field names stay stable: features pass data by these keys.
import { BOLD, GRAY, HAIRLINE, INK, REGULAR, RULE, SEMIBOLD, SIZE, TRACKING } from "./pdf-style.mjs";

export const LEFT = 15;
export const RIGHT = 195;
export const WIDTH = 180;
/** First line under the 55 mm letterhead reserve. */
export const TOP = 55;
/** 9 pt rows on a 5 mm pitch, so a text column lines up with its amounts. */
export const ROW_LINE_HEIGHT = 5 / (9 * 0.3528);

export const text = (name, x, y, width, height, fontSize, fontName, extra = {}) => ({
  name, type: "text", position: { x, y }, width, height, fontSize, fontName,
  alignment: "left", verticalAlignment: "top", lineHeight: 1.2, characterSpacing: 0,
  fontColor: INK, content: "", ...extra,
});
export const fixed = (name, x, y, width, height, fontSize, fontName, content, extra = {}) =>
  text(name, x, y, width, height, fontSize, fontName, { content, readOnly: true, ...extra });
export const line = (name, x, y, width, color = RULE) => ({
  name, type: "line", position: { x, y }, width, height: HAIRLINE, color, readOnly: true, content: "",
});

const caps = { fontColor: GRAY, characterSpacing: TRACKING };
const right = { alignment: "right" };

/** Title, Bold 16 pt, page 1 only. */
export const title = (name, y = TOP, width = 110) => text(name, LEFT, y, width, 8, SIZE.title, BOLD);
/** Uppercase 8 pt gray label (a field, so features can still word it). */
export const label = (name, x, y, width = 40, extra = {}) =>
  text(name, x, y, width, 4, SIZE.small, SEMIBOLD, { ...caps, ...extra });
/** 9.5 pt value. */
export const value = (name, x, y, width, height = 5, extra = {}) =>
  text(name, x, y, width, height, SIZE.body, REGULAR, extra);
/** Section header, Semibold 11 pt uppercase, tracked. */
export const section = (name, x, y, width = WIDTH) =>
  text(name, x, y, width, 6, SIZE.section, SEMIBOLD, { characterSpacing: TRACKING });
/** Table header: left and right-aligned labels over a 0.5 pt rule. */
export const tableHead = (prefix, y, leftName, rightName, left = LEFT, right_ = RIGHT) => [
  label(leftName, left + 1.5, y + 1, 90),
  label(rightName, right_ - 61.5, y + 1, 60, right),
  line(`${prefix}HeadRule`, left, y + 6, right_ - left),
];
/** Rows of a flat table: text left, amounts right, on the same 5 mm pitch. */
export const rows = (leftName, rightName, y, height, left = LEFT, right_ = RIGHT, rightWidth = 45) => [
  text(leftName, left + 1.5, y + 1, right_ - left - rightWidth - 3, height, SIZE.table, REGULAR, { lineHeight: ROW_LINE_HEIGHT }),
  ...(rightName ? [text(rightName, right_ - rightWidth - 1.5, y + 1, rightWidth, height, SIZE.table, REGULAR,
    { lineHeight: ROW_LINE_HEIGHT, ...right })] : []),
];
/** Signature: 0.5 pt line, 60 mm, right-aligned; name and role beneath. */
export const signature = (roleName, y = 262, nameName = null) => [
  line("signatureLine", RIGHT - 60, y, 60),
  ...(nameName ? [text(nameName, RIGHT - 60, y + 1.5, 60, 5, SIZE.body, SEMIBOLD)] : []),
  text(roleName, RIGHT - 60, y + (nameName ? 6.5 : 1.5), 60, 4, SIZE.small, REGULAR, { fontColor: GRAY }),
];
export const rightValue = (name, y, width = 80, extra = {}) =>
  value(name, RIGHT - width, y, width, 5, { ...right, ...extra });

/** A4 page with the page number as the only footer. */
export const a4 = (schemas, sampledata) => ({
  basePdf: {
    width: 210, height: 297, padding: [15, 15, 15, 15],
    staticSchema: [fixed("pageNumber", LEFT, 286, WIDTH, 4, SIZE.small, REGULAR,
      "Page {currentPage} of {totalPages}", { alignment: "center", fontColor: GRAY })],
  },
  schemas: [schemas],
  sampledata: [sampledata],
});
