import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import {
  dismissAutostartPrompt, getDesktopPrefs, isDesktopShell, setAutostart, setMinimizeToTray,
} from "../api/desktopApi";

const KEY = ["desktop-prefs"] as const;

export function useDesktopPrefs() {
  return useQuery({ queryKey: KEY, queryFn: getDesktopPrefs, enabled: isDesktopShell() });
}

function usePrefMutation<T>(fn: (value: T) => Promise<unknown>, success?: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: fn,
    onSuccess: () => {
      if (success) toast.success(success);
      return client.invalidateQueries({ queryKey: KEY });
    },
    onError: (error: Error) => toast.error(error.message),
  });
}

export const useSetAutostart = () => usePrefMutation(setAutostart, "Auto-start updated");
export const useSetMinimizeToTray = () => usePrefMutation(setMinimizeToTray, "Close button updated");
export const useDismissAutostartPrompt = () => usePrefMutation(() => dismissAutostartPrompt());
