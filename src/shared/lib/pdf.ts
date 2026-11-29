import { openPath } from "@tauri-apps/plugin-opener";
import { z } from "zod";

import { apiCall, deviceCommand } from "./api";
import { isAndroidApp } from "./platform";
import { getServerUrl } from "./serverConfig";
import { isTauri } from "./tauri";

const templateSchema = z.object({
  templateJson: z.string().min(1),
});
const pathSchema = z.string().min(1);
const engineSchema = z.enum(["pdfme", "printpdf"]);

export type PdfData = Record<string, unknown>;

/** pdfme inputs are flat; complex values are serialised for text fields. */
export function normalizePdfInput(data: PdfData): Record<string, string | number> {
  return Object.fromEntries(
    Object.entries(data).map(([key, value]) => [
      key,
      typeof value === "string" || typeof value === "number"
        ? value
        : value === null || value === undefined
          ? ""
          : JSON.stringify(value),
    ]),
  );
}

export function pdfmePluginMap(plugins: typeof import("@pdfme/schemas")) {
  return {
    text: plugins.text,
    image: plugins.image,
    line: plugins.line,
    rectangle: plugins.rectangle,
  };
}

/** Generate bytes from a template object; used by renderPdf and designer preview. */
export async function generatePdfBytes(
  template: unknown,
  data: PdfData,
): Promise<Uint8Array> {
  const [{ generate }, schemas] = await Promise.all([
    import("@pdfme/generator"),
    import("@pdfme/schemas"),
  ]);
  return generate({
    template: template as Parameters<typeof generate>[0]["template"],
    inputs: [normalizePdfInput(data)],
    plugins: pdfmePluginMap(schemas),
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

/** `previewPdfBytes` for PDFs downloaded with `apiDownload`. */
export async function openPdfBlob(blob: Blob, name: string): Promise<void> {
  await previewPdfBytes(new Uint8Array(await blob.arrayBuffer()), name);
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
  const engine = await apiCall(
    "GET",
    "/get_pdf_engine",
    { kind },
    engineSchema,
  );
  if (engine === "printpdf") {
    await legacy();
    return;
  }

  const template = await apiCall(
    "GET",
    "/get_pdf_template",
    { kind },
    templateSchema,
  );
  const bytes = await generatePdfBytes(JSON.parse(template.templateJson), data);
  const filename = `${kind}-${Date.now()}.pdf`;
  if (await usesHttp()) {
    await previewPdfBytes(bytes, filename);
    return;
  }
  const path = await apiCall(
    "POST",
    "/pdf/save",
    { bytes: Array.from(bytes), defaultName: filename },
    pathSchema,
  );
  await openPath(path);
}
