import { openPath } from "@tauri-apps/plugin-opener";
import { z } from "zod";

import { apiCall, apiDownload } from "@/shared/lib/api";
import { getServerUrl } from "@/shared/lib/serverConfig";
import { isTauri } from "@/shared/lib/tauri";
import { idSchema } from "@/shared/schemas/primitives";

export type ThermalKind = "token" | "invoice";

const pathSchema = z.string().min(1);

function openBlob(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.target = "_blank";
  anchor.rel = "noopener,noreferrer";
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

/**
 * Desktop opens the host-generated file in the system print dialog. Phone/LAN
 * clients receive the same PDF bytes from an authenticated named route.
 */
export async function openThermalDocument(
  visitId: number,
  kind: ThermalKind,
): Promise<void> {
  const id = idSchema.parse(visitId);
  if (isTauri() && (await getServerUrl()) === null) {
    const command = kind === "token" ? "/generate_token_slip" : "/generate_invoice_receipt";
    const path = await apiCall("POST", command, { visitId: id }, pathSchema);
    await openPath(path);
    await apiCall("POST", "/mark_thermal_printed", { visitId: id, kind }, z.boolean());
    return;
  }
  const blob = await apiDownload(`/thermal/${kind}/${id}`);
  openBlob(blob, `${kind}-${id}.pdf`);
}
