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
async function openDocument(command: string, surgeryId: number, url: string, name: string) {
  if (await isDesktopHost()) {
    await openPath(await apiCall("POST", command, { surgeryId }, pathSchema));
    return;
  }
  await openPdfBlob(await apiDownload(url), name);
}

/** A4, routed to the desk's default printer from the PDF viewer. */
export const openOperativeNotes = (surgeryId: number) =>
  openDocument("/generate_operative_notes", surgeryId, `/ot/operative-notes/${surgeryId}`,
    `operative-notes-${surgeryId}.pdf`);

export const openSafetyChecklist = (surgeryId: number) =>
  openDocument("/generate_surgical_checklist", surgeryId, `/ot/checklist/${surgeryId}`,
    `surgical-checklist-${surgeryId}.pdf`);

export const openBookingSlip = (surgeryId: number) =>
  openDocument("/generate_ot_booking_slip", surgeryId, `/thermal/ot-booking/${surgeryId}`,
    `ot-booking-${surgeryId}.pdf`);

/** The host prints the 80mm slip on the token-slip printer; a printer problem opens the PDF. */
export async function printBookingSlip(surgeryId: number): Promise<void> {
  if (!(await isDesktopHost())) {
    await openBookingSlip(surgeryId);
    return;
  }
  await withPrintFallback(
    () => apiCall("POST", "/print_ot_booking_slip", { surgeryId }, z.boolean()),
    () => openBookingSlip(surgeryId),
  );
}
