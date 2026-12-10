import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  getAllEarningsForDate,
  getDoctorCompensation,
  getEarningsVisits,
  getStaffCompensation,
  saveDoctorCompensation,
  saveStaffCompensation,
} from "../api/earningsApi";
import type { DoctorCompensationInput, StaffCompensationInput } from "../schemas/earningsSchema";

export const earningsKeys = {
  all: ["earnings"] as const,
  day: (date: string) => [...earningsKeys.all, "day", date] as const,
  visits: (type: string, id: number, date: string) => [...earningsKeys.all, "visits", type, id, date] as const,
  doctorComp: (id: number) => [...earningsKeys.all, "compensation", "doctor", id] as const,
  staffComp: (id: number) => [...earningsKeys.all, "compensation", "staff", id] as const,
};

export function useDayEarnings(date: string, enabled = true) {
  return useQuery({ queryKey: earningsKeys.day(date), queryFn: () => getAllEarningsForDate(date), enabled });
}

export function useEarningsVisits(subjectType: string, subjectId: number, date: string) {
  return useQuery({
    queryKey: earningsKeys.visits(subjectType, subjectId, date),
    queryFn: () => getEarningsVisits(subjectType, subjectId, date),
  });
}

export function useDoctorCompensation(doctorId: number) {
  return useQuery({ queryKey: earningsKeys.doctorComp(doctorId), queryFn: () => getDoctorCompensation(doctorId) });
}

export function useStaffCompensation(staffId: number) {
  return useQuery({ queryKey: earningsKeys.staffComp(staffId), queryFn: () => getStaffCompensation(staffId) });
}

export function useSaveDoctorCompensation() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: DoctorCompensationInput }) => saveDoctorCompensation(id, input),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: earningsKeys.all });
      void queryClient.invalidateQueries({ queryKey: ["doctors"] });
    },
  });
}

export function useSaveStaffCompensation() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: StaffCompensationInput }) => saveStaffCompensation(id, input),
    onSuccess: () => void queryClient.invalidateQueries({ queryKey: earningsKeys.all }),
  });
}
