import { useQuery } from "@tanstack/react-query";

import {
  getConsentScan,
  getOtDashboard,
  getOtSettings,
  getSurgery,
  listOtNurses,
  listOtRooms,
  listSurgeries,
} from "../api/otApi";
import type { SurgeryFilter } from "../schemas/otSchema";

export const otKeys = {
  all: ["ot"] as const,
  settings: () => [...otKeys.all, "settings"] as const,
  rooms: (includeInactive: boolean) => [...otKeys.all, "rooms", includeInactive] as const,
  nurses: () => [...otKeys.all, "nurses"] as const,
  dashboard: () => [...otKeys.all, "dashboard"] as const,
  surgeries: (filter: SurgeryFilter) => [...otKeys.all, "surgeries", filter] as const,
  surgery: (id: number) => [...otKeys.all, "surgery", id] as const,
  consent: (id: number) => [...otKeys.all, "consent", id] as const,
};

export const useOtSettings = () => useQuery({ queryKey: otKeys.settings(), queryFn: getOtSettings });

export const useOtRooms = (includeInactive = false) =>
  useQuery({ queryKey: otKeys.rooms(includeInactive), queryFn: () => listOtRooms(includeInactive) });

export const useOtNurses = () => useQuery({ queryKey: otKeys.nurses(), queryFn: listOtNurses });

/** Live board: refreshes every 30s so status changes from the theatre show up. */
export const useOtDashboard = () =>
  useQuery({ queryKey: otKeys.dashboard(), queryFn: getOtDashboard, refetchInterval: 30_000 });

export const useSurgeries = (filter: SurgeryFilter, enabled = true) =>
  useQuery({ queryKey: otKeys.surgeries(filter), queryFn: () => listSurgeries(filter), enabled });

/** Rounds are added on the nurse's phone, so the detail page polls. */
export const useSurgery = (id: number) =>
  useQuery({ queryKey: otKeys.surgery(id), queryFn: () => getSurgery(id), enabled: id > 0, refetchInterval: 20_000 });

export const useConsentScan = (id: number, enabled: boolean) =>
  useQuery({ queryKey: otKeys.consent(id), queryFn: () => getConsentScan(id), enabled });
