import { isTauri } from "@/shared/lib/tauri";

const LABEL = "queue-display";

/** Opens the waiting-room feed in a second Tauri window (new tab on web). */
export async function openQueueDisplayWindow(): Promise<void> {
  if (!isTauri()) {
    window.open("/queue-display", "_blank", "noopener,noreferrer");
    return;
  }

  const { WebviewWindow } = await import("@tauri-apps/api/webviewWindow");
  const existing = await WebviewWindow.getByLabel(LABEL);
  if (existing) {
    await existing.setFocus();
    return;
  }

  const display = new WebviewWindow(LABEL, {
    url: "/queue-display",
    title: "Bismi Complex Hospital — Queue Display",
    width: 1280,
    height: 800,
    minWidth: 800,
    minHeight: 600,
    center: true,
    resizable: true,
  });
  await display.setFocus();
}
