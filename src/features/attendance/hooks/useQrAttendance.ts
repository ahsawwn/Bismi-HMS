import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  cancelOverride,
  decideOverride,
  getMyAttendanceState,
  getQrSettings,
  issueAttendanceQr,
  listOverrides,
  requestOverride,
  scanStationCode,
} from "../api/qrAttendanceApi";
import { attendanceKeys } from "./useAttendance";

export const qrKeys = {
  settings: ["attendance-qr-settings"] as const,
  /** The station's current code; SSE `attendance_qr_used` invalidates it. */
  station: (deviceId: string) => ["attendance-qr", deviceId] as const,
  state: () => [...attendanceKeys.all, "state"] as const,
  overrides: (pendingOnly: boolean) => [...attendanceKeys.all, "overrides", pendingOnly] as const,
};

export function useQrSettings() {
  return useQuery({ queryKey: qrKeys.settings, queryFn: getQrSettings, staleTime: 60_000 });
}

/**
 * The station's code. Each fetch issues a fresh one, so it refetches every
 * `refreshSeconds` (before the code's TTL) and at once when a scan spends it.
 */
export function useStationQr(deviceId: string, refreshSeconds: number | undefined, enabled: boolean) {
  return useQuery({
    queryKey: qrKeys.station(deviceId),
    queryFn: () => issueAttendanceQr(deviceId),
    enabled: enabled && refreshSeconds !== undefined,
    refetchInterval: (refreshSeconds ?? 45) * 1000,
    refetchIntervalInBackground: true,
    refetchOnWindowFocus: true,
    staleTime: 0,
    gcTime: 0,
    retry: 1,
  });
}

export function useMyAttendanceState(enabled = true) {
  return useQuery({ queryKey: qrKeys.state(), queryFn: getMyAttendanceState, enabled });
}

function useInvalidate() {
  const queryClient = useQueryClient();
  return () => queryClient.invalidateQueries({ queryKey: attendanceKeys.all });
}

export function useScanStationCode() {
  const queryClient = useQueryClient();
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: scanStationCode,
    onSuccess: () => {
      void invalidate();
      void queryClient.invalidateQueries({ queryKey: ["shifts"] });
    },
  });
}

export function useRequestOverride() {
  const invalidate = useInvalidate();
  return useMutation({ mutationFn: requestOverride, onSuccess: invalidate });
}

export function useCancelOverride() {
  const invalidate = useInvalidate();
  return useMutation({ mutationFn: cancelOverride, onSuccess: invalidate });
}

export function useOverrideRequests(pendingOnly: boolean, enabled = true) {
  return useQuery({
    queryKey: qrKeys.overrides(pendingOnly),
    queryFn: () => listOverrides(pendingOnly),
    enabled,
    refetchInterval: 30_000,
  });
}

export function useDecideOverride() {
  const queryClient = useQueryClient();
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: decideOverride,
    onSuccess: () => {
      void invalidate();
      void queryClient.invalidateQueries({ queryKey: ["shifts"] });
    },
  });
}
