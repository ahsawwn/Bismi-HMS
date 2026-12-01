import { openPdfBlob } from "@/shared/lib/pdf";
import { isAndroidApp } from "@/shared/lib/platform";

/** Android has no blob downloads: the system viewer opens it and can save/share. */
export async function downloadBlob(blob: Blob, name: string): Promise<void> {
  if (isAndroidApp()) {
    await openPdfBlob(blob, name);
    return;
  }
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = name;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}
