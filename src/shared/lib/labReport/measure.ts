import type { Font, Schema } from "@pdfme/common";
import { measureTextHeight } from "@pdfme/schemas/utils";

type Cache = Map<string | number, unknown>;
type TextSchema = Parameters<typeof measureTextHeight>[0]["schema"];

/** Wrapped height in millimetres, measured exactly as pdfme will draw it. */
export function textHeight(
  style: Schema,
  value: string,
  font: Font,
  cache: Cache,
  width = style.width,
): Promise<number> {
  const schema = { ...style, width } as unknown as TextSchema;
  return measureTextHeight({ value, schema, font, _cache: cache });
}

/** Width of a single line: the narrowest box it does not wrap in. */
export async function textWidth(
  style: Schema,
  value: string,
  font: Font,
  cache: Cache,
): Promise<number> {
  // One glyph never wraps, so the search below would shrink to nothing: measure two, halve it.
  if ([...value].length === 1) return (await textWidth(style, value + value, font, cache)) / 2;
  let narrow = 0;
  let wide = style.width;
  const oneLine = await textHeight(style, "x", font, cache);
  while (wide - narrow > 0.25) {
    const middle = (narrow + wide) / 2;
    const wraps = (await textHeight(style, value, font, cache, middle)) > oneLine + 0.1;
    if (wraps) narrow = middle;
    else wide = middle;
  }
  return wide;
}
