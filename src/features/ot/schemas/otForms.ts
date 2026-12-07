import { z } from "zod";

import { COMPONENTS } from "@/features/bloodbank/schemas/bloodbankSchema";
import { ANESTHESIA_TYPES, FITNESS } from "./otSchema";

const optionalId = z.number().int().positive().nullable();
const optionalText = (max: number) => z.string().max(max, `Up to ${max} characters`);

export const planFormSchema = z.object({
  otRoomId: z.number({ error: "Choose an OT room" }).int().positive("Choose an OT room"),
  scheduledDate: z.string({ error: "Pick a date" }).regex(/^\d{4}-\d{2}-\d{2}$/, "Pick a date"),
  scheduledStart: z.string().regex(/^([01]\d|2[0-3]):[0-5]\d$/, "Use HH:MM (24-hour)"),
  scheduledDurationMinutes: z.number().int().min(5, "At least 5 minutes").max(1440, "At most 24 hours"),
  primarySurgeonId: z.number({ error: "Choose the surgeon" }).int().positive("Choose the surgeon"),
  assistantSurgeonId: optionalId,
  anesthetistId: optionalId,
  scrubNurseId: optionalId,
  circulatingNurseId: optionalId,
  procedureName: z.string().trim().min(1, "Enter the procedure").max(200),
  diagnosis: optionalText(4000),
  anesthesiaType: z.enum(ANESTHESIA_TYPES).nullable(),
  preOpNotes: optionalText(4000),
  fitnessStatus: z.enum(FITNESS).nullable(),
  consentConfirmed: z.boolean(),
  notes: optionalText(4000),
});
export type PlanForm = z.infer<typeof planFormSchema>;

export const scheduleFormSchema = planFormSchema.extend({
  otChargePaise: z.number().int().min(0),
  surgeryChargePaise: z.number().int().min(0),
  anesthesiaChargePaise: z.number().int().min(0),
  bloodUnits: z.number().int().min(0).max(10),
  bloodComponent: z.enum(COMPONENTS),
});
export type ScheduleForm = z.infer<typeof scheduleFormSchema>;

export const notesFormSchema = z.object({
  intraOpFindings: optionalText(4000),
  procedurePerformed: optionalText(4000),
  complications: optionalText(4000),
  estimatedBloodLossMl: z.number().int().min(0).max(20000).nullable(),
  postOpPlan: optionalText(4000),
  postOpDiet: optionalText(4000),
  postOpMobility: optionalText(4000),
  postOpDrains: optionalText(4000),
  postOpFollowUp: optionalText(4000),
});
export type NotesForm = z.infer<typeof notesFormSchema>;

export const consumableFormSchema = z
  .object({
    name: z.string().trim().min(1, "Enter the item").max(120),
    quantity: z.number().int().min(1).max(1000),
    unitPricePaise: z.number().int().min(0),
    isImplant: z.boolean(),
    lotNumber: z.string().max(80),
    notes: z.string().max(500),
  })
  .refine((value) => !value.isImplant || value.lotNumber.trim() !== "", {
    path: ["lotNumber"],
    message: "Implants need a lot number",
  });
export type ConsumableForm = z.infer<typeof consumableFormSchema>;

export const chargesFormSchema = z.object({
  otChargePaise: z.number().int().min(0),
  surgeryChargePaise: z.number().int().min(0),
  anesthesiaChargePaise: z.number().int().min(0),
});
export type ChargesForm = z.infer<typeof chargesFormSchema>;

export const postponeFormSchema = z.object({
  date: z.string().regex(/^\d{4}-\d{2}-\d{2}$/, "Pick the new date"),
  start: z.string().regex(/^([01]\d|2[0-3]):[0-5]\d$/, "Use HH:MM (24-hour)"),
  reason: z.string().trim().min(1, "A reason is required").max(500),
});
export type PostponeForm = z.infer<typeof postponeFormSchema>;

export const roomFormSchema = z.object({
  name: z.string().trim().min(1, "Enter a name").max(60),
  roomType: z.enum(["major", "minor", "procedure"]),
  notes: z.string().max(500),
});
export type RoomForm = z.infer<typeof roomFormSchema>;
