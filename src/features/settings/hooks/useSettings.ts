import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  backupDatabase,
  listAuditLog,
  listSettings,
  restoreDatabase,
  updateSetting,
} from "../api/settingsApi";

export const settingsKeys = {
  all: ["settings"] as const,
  values: () => [...settingsKeys.all, "values"] as const,
  audit: () => [...settingsKeys.all, "audit"] as const,
};

export function useSettings() {
  return useQuery({ queryKey: settingsKeys.values(), queryFn: listSettings });
}

export function useAuditLog() {
  return useQuery({ queryKey: settingsKeys.audit(), queryFn: listAuditLog });
}

export function useUpdateSettings() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (entries: Array<{ key: string; value: string }>) => {
      for (const entry of entries) {
        await updateSetting(entry.key, entry.value);
      }
    },
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: settingsKeys.values() });
      void queryClient.invalidateQueries({ queryKey: settingsKeys.audit() });
    },
  });
}

export function useBackupDatabase() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: backupDatabase,
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: settingsKeys.audit() });
    },
  });
}

export function useRestoreDatabase() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: restoreDatabase,
    onSuccess: () => {
      // A restored database replaces every table, so every cached view is stale.
      void queryClient.invalidateQueries();
    },
  });
}
