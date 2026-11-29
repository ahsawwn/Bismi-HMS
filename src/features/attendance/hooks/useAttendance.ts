import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  checkIn,
  checkOut,
  createShiftCloseOtp,
  getAttendanceRoster,
  getMyAttendance,
  listAttendance,
} from "../api/attendanceApi";
import type { AttendanceRange } from "../schemas/attendanceSchema";

export const attendanceKeys = {
  all: ["attendance"] as const,
  me: () => [...attendanceKeys.all, "me"] as const,
  roster: () => [...attendanceKeys.all, "roster"] as const,
  history: (range: AttendanceRange) => [...attendanceKeys.all, "history", range] as const,
};

export function useMyAttendance(enabled = true) {
  return useQuery({ queryKey: attendanceKeys.me(), queryFn: getMyAttendance, enabled });
}

export function useAttendanceRoster() {
  return useQuery({
    queryKey: attendanceKeys.roster(),
    queryFn: getAttendanceRoster,
    // Reception watches staff arrive and leave from other devices.
    refetchInterval: 30_000,
  });
}

/** Admin-only history (mounted only for admins); idle while the range is inverted. */
export function useAttendanceHistory(range: AttendanceRange) {
  return useQuery({
    queryKey: attendanceKeys.history(range),
    queryFn: () => listAttendance(range),
    enabled: range.from <= range.to,
  });
}

function useInvalidateAttendance() {
  const queryClient = useQueryClient();
  return () => queryClient.invalidateQueries({ queryKey: attendanceKeys.all });
}

export function useCheckIn() {
  const invalidate = useInvalidateAttendance();
  return useMutation({ mutationFn: checkIn, onSuccess: invalidate });
}

export function useCheckOut() {
  const invalidate = useInvalidateAttendance();
  return useMutation({ mutationFn: checkOut, onSuccess: invalidate });
}

export function useCreateShiftCloseOtp() {
  return useMutation({ mutationFn: createShiftCloseOtp });
}
