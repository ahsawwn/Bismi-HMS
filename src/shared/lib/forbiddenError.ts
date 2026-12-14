import { z } from "zod";
import { toast } from "sonner";

import type { ApiError } from "./api";

/** Mirrors package.json's version; there is no runtime build-info command yet. */
const APP_BUILD = "0.1.1";

const forbiddenDetailSchema = z.object({
  roleLabel: z.string(),
  missingCapabilities: z.array(z.string()),
  missingCapabilityLabels: z.array(z.string()),
  critical: z.boolean(),
});

/**
 * Shows the capability-gate 403 from `mark_token_done` / `save_consultation`
 * (and any other CONSULT_ROLES-gated action) with its role/capability detail.
 * For a critical capability it adds a "Copy error details" action so an
 * admin can take the exact role/capability/time/user to Settings → Roles.
 */
export function showForbiddenToast(error: ApiError, username: string): void {
  if (error.code !== "FORBIDDEN") {
    toast.error(error.message);
    return;
  }
  const parsed = forbiddenDetailSchema.safeParse(error.data);
  if (!parsed.success || !parsed.data.critical) {
    toast.error(error.message);
    return;
  }
  const detail = parsed.data;
  const details = [
    `Role: ${detail.roleLabel}`,
    `Missing capability: ${detail.missingCapabilityLabels.join(", ")}`,
    `Time: ${new Date().toISOString().replace("T", " ").slice(0, 19)}`,
    `User: ${username}`,
    `Build: ${APP_BUILD}`,
  ].join("\n");
  toast.error(error.message, {
    action: {
      label: "Copy error details",
      onClick: () => void navigator.clipboard?.writeText(details),
    },
  });
}
