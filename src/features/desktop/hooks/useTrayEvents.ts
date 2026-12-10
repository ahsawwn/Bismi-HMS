import { useEffect } from "react";
import { useNavigate } from "react-router-dom";

import { isDesktopShell } from "../api/desktopApi";

/** Must match `desktop::tray::CHECK_UPDATES_EVENT` in Rust. */
const CHECK_UPDATES_EVENT = "tray:check_updates";

/** Tray → "Check for Updates" opens Settings → About (the window is shown by Rust). */
export function useTrayEvents() {
  const navigate = useNavigate();
  useEffect(() => {
    if (!isDesktopShell()) return;
    let unlisten: (() => void) | undefined;
    let cancelled = false;
    void import("@tauri-apps/api/event").then(({ listen }) =>
      listen(CHECK_UPDATES_EVENT, () => navigate("/settings/about")).then((stop) => {
        if (cancelled) stop();
        else unlisten = stop;
      }),
    );
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [navigate]);
}
