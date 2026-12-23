import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  backupDatabase,
  getLanInfo,
  getPrintPreferences,
  listAuditLog,
  listPrinters,
  openWindowsPrinterSettings,
  probeLanServer,
  listSettings,
  restoreDatabase,
  searchAuditLog,
  testPrint,
  updateSetting,
} from "../api/settingsApi";
import type { AuditFilter } from "../schemas/settingsSchema";

export const settingsKeys = {
  all: ["settings"] as const,
  values: () => [...settingsKeys.all, "values"] as const,
  printPreferences: () => [...settingsKeys.all, "print-preferences"] as const,
  lanInfo: () => [...settingsKeys.all, "lan-info"] as const,
  audit: (filter?: AuditFilter) =>
    [...settingsKeys.all, "audit", filter ?? {}] as const,
};

export function useSettings() {
  return useQuery({ queryKey: settingsKeys.values(), queryFn: listSettings });
}

export function useLanInfo() {
  return useQuery({ queryKey: settingsKeys.lanInfo(), queryFn: getLanInfo });
}

/** Re-scans Windows' printer list; used on mount and by "Refresh list". */
export function usePrinters() {
  return useQuery({
    queryKey: ["printers"],
    queryFn: listPrinters,
    staleTime: 0,
  });
}

export function useOpenWindowsPrinterSettings() {
  return useMutation({ mutationFn: openWindowsPrinterSettings });
}

export function useTestPrint() {
  return useMutation({ mutationFn: testPrint });
}

/** One-off reachability test of the address phones use; nothing is cached. */
export function useLanProbe() {
  return useMutation({
    mutationFn: ({ host, port }: { host: string; port: number }) => probeLanServer(host, port),
  });
}

export function usePrintPreferences(enabled = true) {
  return useQuery({
    queryKey: settingsKeys.printPreferences(),
    queryFn: getPrintPreferences,
    enabled,
  });
}

export function useAuditLog(filter?: AuditFilter) {
  return useQuery({
    queryKey: settingsKeys.audit(filter),
    queryFn: () => (filter ? searchAuditLog(filter) : listAuditLog()),
  });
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
      void queryClient.invalidateQueries({ queryKey: settingsKeys.lanInfo() });
      // Payment preferences and Raast codes are built from settings.
      void queryClient.invalidateQueries({ queryKey: ["payments"] });
      void queryClient.invalidateQueries({ queryKey: settingsKeys.printPreferences() });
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
