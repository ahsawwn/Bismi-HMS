import { useEffect, useRef } from "react";
import { toast } from "sonner";

import { isDesktopShell } from "@/features/desktop/api/desktopApi";
import { takeAppliedUpdateVersion } from "../api/updateApi";

/** Once per app start: if the last install just applied a version, say so. */
export function useAppliedUpdateToast(enabled: boolean) {
  const shown = useRef(false);
  useEffect(() => {
    if (!enabled || shown.current || !isDesktopShell()) return;
    shown.current = true;
    void takeAppliedUpdateVersion().then((version) => {
      if (version) toast.success(`Updated to v${version}`);
    });
  }, [enabled]);
}
