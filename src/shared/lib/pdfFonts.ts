import type { Font } from "@pdfme/common";

import boldUrl from "@/assets/fonts/source-sans-3/SourceSans3-Bold.ttf?url";
import italicUrl from "@/assets/fonts/source-sans-3/SourceSans3-It.ttf?url";
import regularUrl from "@/assets/fonts/source-sans-3/SourceSans3-Regular.ttf?url";
import semiboldUrl from "@/assets/fonts/source-sans-3/SourceSans3-Semibold.ttf?url";

const SOURCES: Record<string, string> = {
  SourceSans: regularUrl,
  SourceSansSemibold: semiboldUrl,
  SourceSansBold: boldUrl,
  SourceSansItalic: italicUrl,
};
const loaded = new Map<string, Promise<Uint8Array<ArrayBuffer>>>();

async function fetchFont(url: string): Promise<Uint8Array<ArrayBuffer>> {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  const bytes = new Uint8Array(await response.arrayBuffer());
  // A missing asset can come back as the SPA's index.html with status 200.
  if (bytes[0] !== 0 || bytes[1] !== 1) throw new Error("not a TrueType font");
  return bytes;
}

/**
 * Source Sans 3 plus pdfme's built-in Roboto, which stays the fallback so templates
 * without a font name keep their look. A weight that cannot be loaded is drawn in
 * Roboto: pdfme needs real font files, so PDF's standard Helvetica is not usable.
 * Bytes rather than base64, because pdfme's designer passes strings to `url(...)`.
 */
export async function loadPdfFonts(): Promise<Font> {
  const { getDefaultFont } = await import("@pdfme/common");
  const font: Font = { ...getDefaultFont() };
  const { data: fallback } = Object.values(font)[0];
  await Promise.all(
    Object.entries(SOURCES).map(async ([name, url]) => {
      try {
        const bytes = loaded.get(name) ?? fetchFont(url);
        loaded.set(name, bytes);
        font[name] = { data: await bytes };
      } catch (error) {
        loaded.delete(name);
        console.warn(`PDF font ${name} unavailable, using the default font`, error);
        font[name] = { data: fallback };
      }
    }),
  );
  return font;
}
