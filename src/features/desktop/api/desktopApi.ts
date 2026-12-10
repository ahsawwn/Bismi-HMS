import { z } from "zod";

import { deviceCommand } from "@/shared/lib/api";
import { isAndroidApp } from "@/shared/lib/platform";
import { isTauri } from "@/shared/lib/tauri";

/** The Windows/macOS/Linux desktop shell: it has a tray and an OS auto-start entry. */
export function isDesktopShell(): boolean {
  return isTauri() && !isAndroidApp();
}

export const desktopPrefsSchema = z.object({
  minimizeToTray: z.boolean(),
  autostartEnabled: z.boolean(),
  autostartConfigured: z.boolean(),
});
export type DesktopPrefs = z.infer<typeof desktopPrefsSchema>;

const nothing = z.null();

// Device-local IPC commands (never sent over HTTP): they change this PC only.
export const getDesktopPrefs = () => deviceCommand("get_desktop_prefs", desktopPrefsSchema);

export const setAutostart = (enabled: boolean) =>
  deviceCommand(enabled ? "enable_autostart" : "disable_autostart", nothing);

export const dismissAutostartPrompt = () => deviceCommand("dismiss_autostart_prompt", nothing);

export const setMinimizeToTray = (enabled: boolean) =>
  deviceCommand("set_minimize_to_tray", nothing, { enabled });
