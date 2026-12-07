import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import type { ChargesForm, ConsumableForm, NotesForm, PlanForm, RoomForm, ScheduleForm } from "../schemas/otForms";
import {
  consentScanSchema,
  otDashboardSchema,
  otNurseSchema,
  otRoomSchema,
  otSettingsSchema,
  surgeryDetailSchema,
  surgerySchema,
  type Phase,
  type SurgeryFilter,
} from "../schemas/otSchema";

const blank = (value: string | null | undefined) => (value == null || value.trim() === "" ? null : value.trim());

export const planPayload = (plan: PlanForm) => ({
  ...plan,
  diagnosis: blank(plan.diagnosis),
  preOpNotes: blank(plan.preOpNotes),
  notes: blank(plan.notes),
});

export const getOtSettings = () => apiCall("GET", "/get_ot_settings", undefined, otSettingsSchema);
export const listOtRooms = (includeInactive = false) =>
  apiCall("GET", "/list_ot_rooms", { includeInactive }, z.array(otRoomSchema));
export const listOtNurses = () => apiCall("GET", "/list_ot_nurses", undefined, z.array(otNurseSchema));
export const getOtDashboard = () => apiCall("GET", "/get_ot_dashboard", undefined, otDashboardSchema);
export const listSurgeries = (filter: SurgeryFilter) =>
  apiCall("GET", "/list_surgeries", { filter }, z.array(surgerySchema));
export const getSurgery = (surgeryId: number) => apiCall("GET", "/get_surgery", { surgeryId }, surgeryDetailSchema);
export const getConsentScan = (surgeryId: number) =>
  apiCall("GET", "/get_consent_scan", { surgeryId }, consentScanSchema);

export const createOtRoom = (input: RoomForm) =>
  apiCall("POST", "/create_ot_room", { input: { ...input, notes: blank(input.notes) } }, otRoomSchema);
export const updateOtRoom = (roomId: number, input: RoomForm, active: boolean) =>
  apiCall("POST", "/update_ot_room", { roomId, active, input: { ...input, notes: blank(input.notes) } }, otRoomSchema);

export function scheduleSurgery(visitId: number, form: ScheduleForm) {
  const { otChargePaise, surgeryChargePaise, anesthesiaChargePaise, bloodUnits, bloodComponent, ...plan } = form;
  return apiCall(
    "POST",
    "/schedule_surgery",
    {
      input: {
        visitId,
        ...planPayload(plan),
        otChargePaise,
        surgeryChargePaise,
        anesthesiaChargePaise,
        blood: bloodUnits > 0 ? { component: bloodComponent, units: bloodUnits } : null,
      },
    },
    surgeryDetailSchema,
  );
}

const detail = (command: string, args: Record<string, unknown>) =>
  apiCall("POST", command, args, surgeryDetailSchema);

export const updateSurgery = (surgeryId: number, plan: PlanForm) =>
  detail("/update_surgery", { surgeryId, plan: planPayload(plan) });
export const rescheduleSurgery = (surgeryId: number, date: string, start: string, roomId: number) =>
  detail("/reschedule_surgery", { surgeryId, date, start, roomId });
export const postponeSurgery = (surgeryId: number, date: string, start: string, reason: string) =>
  detail("/postpone_surgery", { surgeryId, date, start, reason });
export const cancelSurgery = (surgeryId: number, reason: string) => detail("/cancel_surgery", { surgeryId, reason });
export const setSurgeryCharges = (surgeryId: number, input: ChargesForm) =>
  detail("/set_surgery_charges", { surgeryId, input });
export const addConsumable = (surgeryId: number, form: ConsumableForm) =>
  detail("/add_surgery_consumable", {
    surgeryId,
    input: { ...form, lotNumber: blank(form.lotNumber), notes: blank(form.notes) },
  });
export const priceConsumable = (consumableId: number, unitPricePaise: number) =>
  detail("/price_surgery_consumable", { consumableId, unitPricePaise });
export const removeConsumable = (consumableId: number) => detail("/remove_surgery_consumable", { consumableId });

export interface ChecklistUpdate {
  items: Record<string, boolean>;
  complete: boolean;
  overrideReason?: string | null;
  notes?: string | null;
}
export const updateChecklist = (surgeryId: number, phase: Phase, input: ChecklistUpdate) =>
  detail("/update_surgical_checklist", { surgeryId, phase, input });

export const startSurgery = (surgeryId: number) => detail("/start_surgery", { surgeryId });
const notesPayload = (form: NotesForm) =>
  Object.fromEntries(Object.entries(form).map(([key, value]) => [key, typeof value === "string" ? blank(value) : value]));
export const saveOperativeNotes = (surgeryId: number, form: NotesForm) =>
  detail("/save_operative_notes", { surgeryId, input: notesPayload(form) });
export const completeSurgery = (surgeryId: number, form: NotesForm) =>
  detail("/complete_surgery", { surgeryId, input: notesPayload(form) });
export const signSurgery = (surgeryId: number) => detail("/sign_surgery", { surgeryId });
export const reopenSurgery = (surgeryId: number, reason: string) => detail("/reopen_surgery", { surgeryId, reason });
export const uploadConsentScan = (surgeryId: number, mime: string, data: string) =>
  detail("/upload_consent_scan", { surgeryId, mime, data });
