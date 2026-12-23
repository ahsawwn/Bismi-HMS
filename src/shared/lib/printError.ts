import { toast } from "sonner";

import type { ApiError } from "./api";

const PRINT_CODES = new Set(["PRINT_DISABLED", "PRINT_NOT_CONFIGURED", "PRINT_PRINTER_NOT_FOUND", "NO_PRINTER"]);

/**
 * Shows a print failure loudly (Settings → Printing's whole point): the
 * backend's message is already actionable ("No thermal printer configured.
 * Go to Settings → Printing."), this just adds a one-click way to get there.
 */
export function printErrorToast(error: unknown, navigate: (path: string) => void): void {
  const message = error instanceof Error ? error.message : "Could not print — try again.";
  const code = (error as ApiError | undefined)?.code;
  if (code && PRINT_CODES.has(code)) {
    toast.error(message, {
      action: { label: "Open Settings", onClick: () => navigate("/settings/printing") },
    });
    return;
  }
  toast.error(message);
}
