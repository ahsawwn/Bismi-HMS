import { useCallback, useRef, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { relaunch } from "@tauri-apps/plugin-process";

import { applyUpdate } from "../api/updateApi";
import { updateProgressSchema, type UpdateProgress } from "../schemas/updateSchema";

export type ApplyUpdatePhase = "idle" | "downloading" | "installing" | "error";

/**
 * Drives one update install: calls `apply_update`, listens for
 * `update:progress`/`update:ready_to_restart`, then relaunches. The backend
 * installer never runs twice at once (it refuses a second call), and this
 * hook never auto-starts — only `run()` does, from an admin's own click.
 */
export function useApplyUpdate() {
  const [phase, setPhase] = useState<ApplyUpdatePhase>("idle");
  const [progress, setProgress] = useState<UpdateProgress | null>(null);
  const [error, setError] = useState<string | null>(null);
  const queryClient = useQueryClient();
  const runningRef = useRef(false);

  const run = useCallback(async () => {
    if (runningRef.current) return;
    runningRef.current = true;
    setPhase("downloading");
    setProgress(null);
    setError(null);

    const unlistenProgress = await listen<unknown>("update:progress", (event) => {
      const parsed = updateProgressSchema.safeParse(event.payload);
      if (parsed.success) setProgress(parsed.data);
    });
    const unlistenReady = await listen("update:ready_to_restart", () => {
      setPhase("installing");
    });

    try {
      await applyUpdate();
      await queryClient.invalidateQueries({ queryKey: ["update", "check"] });
      await relaunch();
    } catch (err) {
      setPhase("error");
      setError(err instanceof Error ? err.message : "Update failed");
    } finally {
      unlistenProgress();
      unlistenReady();
      runningRef.current = false;
    }
  }, [queryClient]);

  const reset = useCallback(() => {
    setPhase("idle");
    setProgress(null);
    setError(null);
  }, []);

  return { phase, progress, error, run, reset };
}
