import { z } from "zod";

import { deviceCommand } from "@/shared/lib/api";
import { updateInfoSchema, type UpdateInfo } from "../schemas/updateSchema";

// Device-local IPC commands (never sent over HTTP): update checks/installs
// are a desktop-only action against GitHub Releases, never the LAN server.
export const checkForUpdate = (): Promise<UpdateInfo | null> =>
  deviceCommand("check_for_update", updateInfoSchema);

export const applyUpdate = (): Promise<null> => deviceCommand("apply_update", z.null());

export const takeAppliedUpdateVersion = (): Promise<string | null> =>
  deviceCommand("take_applied_update_version", z.string().nullable());
