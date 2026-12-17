import type { Template } from "@pdfme/common";
import { openPath } from "@tauri-apps/plugin-opener";
import { z } from "zod";

import { apiCall, deviceCommand } from "./api";
import { fileDocument, type DocumentRef } from "./documents";
import { withDeveloperCredit } from "./pdfCredit";
import { normalizePdfInput, preparePdf, type PdfData } from "./pdfPrepare";
import { isAndroidApp } from "./platform";
import { getServerUrl } from "./serverConfig";
import { isTauri } from "./tauri";

const templateSchema = z.object({
  templateJson: z.string().min(1),
  credit: z.string().nullable().optional(),
});
const pathSchema = z.string().min(1);
const engineSchema = z.enum(["pdfme", "printpdf"]);

export { normalizePdfInput, preparePdf, type PdfData };

export function pdfmePluginMap(plugins: typeof import("@pdfme/schemas")) {
  return {
    text: plugins.text,
    image: plugins.image,
    line: plugins.line,
    rectangle: plugins.rectangle,
    ellipse: plugins.ellipse,
    svg: plugins.svg,
    table: plugins.table,
    list: plugins.list,
    multiVariableText: plugins.multiVariableText,
    radioGroup: plugins.radioGroup,
    select: plugins.select,
    signature: plugins.signature,
    date: plugins.date,
    dateTime: plugins.dateTime,
    time: plugins.time,
    checkbox: plugins.checkbox,
    circleMark: plugins.circleMark,
    ...plugins.barcodes,
  };
}

/**
 * Drops any schema field whose `type` has no entry in the plugin map, so a
 * template referencing a plugin this build doesn't register (an older/
 * foreign template) degrades gracefully instead of throwing inside the
 * designer or the generator.
 */
function withKnownSchemasOnly(template: Template, pluginKeys: Set<string>): Template {
  return {
    ...template,
    schemas: template.schemas.map((page) => page.filter((field) => pluginKeys.has(field.type))),
  };
}

/**
 * Generate bytes from a template object; used by renderPdf and designer preview.
 * `credit` (from `get_active_template`) is added after layout, so it lands on the
 * final pages of an expanded template; null/undefined skips it entirely.
 */
export async function generatePdfBytes(
  template: unknown,
  data: PdfData,
  credit?: string | null,
): Promise<Uint8Array> {
  const [{ generate }, schemas, ready] = await Promise.all([
    import("@pdfme/generator"),
    import("@pdfme/schemas"),
    preparePdf(template as Template, data),
  ]);
  const plugins = pdfmePluginMap(schemas);
  const known = withKnownSchemasOnly(withDeveloperCredit(ready.template, credit), new Set(Object.keys(plugins)));
  return generate({
    template: known,
    inputs: [ready.input],
    plugins,
    options: { font: ready.font },
  });
}

/**
 * Opens PDF bytes in the platform viewer without persisting a server file.
 * Android WebViews ignore blob downloads, so the APK hands the bytes to the
 * device-local `save_pdf_and_open` command (cache dir + FileProvider +
 * ACTION_VIEW → system viewer, which can share/save). Browsers and desktop
 * LAN clients open a blob tab.
 */
export async function previewPdfBytes(bytes: Uint8Array, name: string): Promise<void> {
  if (isAndroidApp()) {
    await deviceCommand("save_pdf_and_open", pathSchema, { bytes: Array.from(bytes), filename: name });
    return;
  }
  const blob = new Blob([new Uint8Array(bytes)], { type: "application/pdf" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = name;
  anchor.target = "_blank";
  anchor.rel = "noopener,noreferrer";
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

/** `previewPdfBytes` for PDFs downloaded with `apiDownload`; `doc` files it too. */
export async function openPdfBlob(blob: Blob, name: string, doc?: DocumentRef): Promise<void> {
  const bytes = new Uint8Array(await blob.arrayBuffer());
  fileDocument(bytes, doc);
  await previewPdfBytes(bytes, name);
}

/** Desktop host: opens a PDF the Rust engine wrote and files a copy. */
export async function openHostPdf(path: string, doc?: DocumentRef): Promise<void> {
  fileDocument(path, doc);
  await openPath(path);
}

async function usesHttp(): Promise<boolean> {
  return !isTauri() || (await getServerUrl()) !== null;
}

/**
 * Renders one PDF kind and opens it. While a kind is on the Rust engine the
 * feature's original opener runs unchanged, so printpdf output stays
 * byte-identical. A kind is switched to pdfme only after side-by-side sign-off.
 */
export async function renderPdf(
  kind: string,
  data: PdfData,
  legacy: () => Promise<string | void>,
): Promise<void> {
  await renderAndSavePdf(kind, data, undefined, legacy);
}

/**
 * `renderPdf` that also files the result in the patient's document library.
 * A legacy opener that returns a host path is filed from that path; one that
 * downloads bytes files them itself (`openPdfBlob(…, doc)`).
 */
export async function renderAndSavePdf(
  kind: string,
  data: PdfData,
  doc: DocumentRef | undefined,
  legacy: () => Promise<string | void>,
): Promise<void> {
  const engine = await apiCall(
    "GET",
    "/get_pdf_engine",
    { kind },
    engineSchema,
  );
  if (engine === "printpdf") {
    const path = await legacy();
    if (path) fileDocument(path, doc);
    return;
  }

  const template = await apiCall(
    "GET",
    "/get_active_template",
    { kind },
    templateSchema,
  );
  const bytes = await generatePdfBytes(JSON.parse(template.templateJson), data, template.credit);
  await openPdfBytes(bytes, `${kind}-${Date.now()}.pdf`, doc);
}

/** Desktop saves on the host and opens the file; every other client gets a blob. */
export async function openPdfBytes(bytes: Uint8Array, filename: string, doc?: DocumentRef): Promise<void> {
  fileDocument(bytes, doc);
  if (await usesHttp()) {
    await previewPdfBytes(bytes, filename);
    return;
  }
  const path = await apiCall(
    "POST",
    "/save_pdf_bytes",
    { bytes: Array.from(bytes), defaultName: filename },
    pathSchema,
  );
  await openPath(path);
}
