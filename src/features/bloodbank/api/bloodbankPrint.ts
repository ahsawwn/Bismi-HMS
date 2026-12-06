import { openPath } from "@tauri-apps/plugin-opener";
import { z } from "zod";

import { withPrintFallback } from "@/features/reception/api/printFallback";
import { apiCall, apiDownload } from "@/shared/lib/api";
import { openPdfBlob } from "@/shared/lib/pdf";
import { getServerUrl } from "@/shared/lib/serverConfig";
import { isTauri } from "@/shared/lib/tauri";

const pathSchema = z.string().min(1);

async function isDesktopHost(): Promise<boolean> {
  return isTauri() && (await getServerUrl()) === null;
}

/** The desktop opens the host file; LAN browsers download the same bytes. */
async function openDocument(command: string, args: Record<string, number>, url: string, name: string) {
  if (await isDesktopHost()) {
    await openPath(await apiCall("POST", command, args, pathSchema));
    return;
  }
  await openPdfBlob(await apiDownload(url), name);
}

export const openCrossmatchReport = (requestId: number) =>
  openDocument("/generate_crossmatch_report", { requestId }, `/blood/crossmatch-report/${requestId}`,
    `crossmatch-${requestId}.pdf`);

export const openTransfusionRecord = (transfusionId: number) =>
  openDocument("/generate_transfusion_record", { transfusionId }, `/blood/transfusion-record/${transfusionId}`,
    `transfusion-${transfusionId}.pdf`);

export const openIssueSlip = (requestId: number) =>
  openDocument("/generate_blood_issue_slip_pdf", { requestId }, `/thermal/blood-issue/${requestId}`,
    `blood-issue-${requestId}.pdf`);

/** The host prints to the 80mm token-slip printer; a printer problem opens the PDF. */
export async function printIssueSlip(requestId: number): Promise<void> {
  if (!(await isDesktopHost())) {
    await openIssueSlip(requestId);
    return;
  }
  await withPrintFallback(
    () => apiCall("POST", "/print_blood_issue_slip", { requestId }, z.boolean()),
    () => openIssueSlip(requestId),
  );
}
