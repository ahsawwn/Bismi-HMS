import { z } from "zod";

import { bloodRequestSchema } from "@/features/bloodbank/schemas/bloodbankSchema";
import { visitChargeSchema } from "@/features/visits/schemas/visitSchema";

export const ANESTHESIA_TYPES = ["general", "spinal", "epidural", "local", "sedation", "regional", "combined"] as const;
export const ROOM_TYPES = ["major", "minor", "procedure"] as const;
export const FITNESS = ["pending", "fit", "fit_with_risk", "unfit"] as const;
export const WOUND_STATUSES = ["clean", "oozing", "infected", "dehisced"] as const;
export const PHASES = ["signin", "timeout", "signout"] as const;
export type Phase = (typeof PHASES)[number];

export const otRoomSchema = z.object({
  id: z.number(),
  name: z.string(),
  roomType: z.string(),
  active: z.boolean(),
  notes: z.string().nullable(),
});
export type OtRoom = z.infer<typeof otRoomSchema>;

export const otNurseSchema = z.object({ id: z.number(), name: z.string() });

const text = z.string().nullable();
/** Money fields are null for roles without finance access. */
const money = z.number().int().nullable();

export const surgerySchema = z.object({
  id: z.number(),
  visitId: z.number(),
  admissionId: z.number().nullable(),
  patientId: z.number().nullable(),
  patientName: z.string(),
  tokenLabel: text,
  wardBed: text,
  otRoomId: z.number(),
  otRoomName: z.string(),
  scheduledDate: z.string(),
  scheduledStart: text,
  scheduledDurationMinutes: z.number(),
  primarySurgeonId: z.number(),
  primarySurgeonName: z.string(),
  assistantSurgeonId: z.number().nullable(),
  assistantSurgeonName: text,
  anesthetistId: z.number().nullable(),
  anesthetistName: text,
  scrubNurseId: z.number().nullable(),
  scrubNurseName: text,
  circulatingNurseId: z.number().nullable(),
  circulatingNurseName: text,
  procedureName: z.string(),
  diagnosis: text,
  anesthesiaType: text,
  status: z.enum(["scheduled", "pre_op", "in_progress", "completed", "cancelled", "postponed"]),
  scheduledByName: text,
  scheduledAt: z.string(),
  startedAt: text,
  endedAt: text,
  actualDurationMinutes: z.number().nullable(),
  preOpNotes: text,
  fitnessStatus: text,
  consentConfirmed: z.boolean(),
  hasConsentScan: z.boolean(),
  intraOpFindings: text,
  procedurePerformed: text,
  complications: text,
  estimatedBloodLossMl: z.number().nullable(),
  postOpPlan: text,
  postOpDiet: text,
  postOpMobility: text,
  postOpDrains: text,
  postOpFollowUp: text,
  surgeonSignatureAt: text,
  surgeonSignatureByName: text,
  otChargePaise: money,
  surgeryChargePaise: money,
  anesthesiaChargePaise: money,
  notes: text,
  statusReason: text,
  statusChangedAt: text,
  postponeCount: z.number(),
  signinDone: z.boolean(),
  timeoutDone: z.boolean(),
  signoutDone: z.boolean(),
  pendingBloodRequests: z.number(),
  primarySurgeonUserId: z.number().nullable(),
  createdAt: z.string(),
});
export type Surgery = z.infer<typeof surgerySchema>;

function camel(snake: string) {
  return snake.split("_").map((part) => part[0].toUpperCase() + part.slice(1)).join("");
}

export const CHECKLIST_ITEMS: Record<Phase, readonly string[]> = {
  signin: ["patient_identity_confirmed", "site_confirmed", "consent_signed", "allergies_checked", "difficult_airway_risk", "blood_loss_risk"],
  timeout: ["team_introductions", "patient_name_confirmed", "procedure_confirmed", "critical_events_reviewed", "imaging_displayed", "antibiotic_given"],
  signout: ["procedure_named", "instrument_count_correct", "specimen_labeled", "equipment_issues", "recovery_plan_reviewed"],
};

/** Flat DTO: `signinSiteConfirmed`, `signinCompletedAt`, … plus `notes`. */
export const checklistSchema = z.record(z.string(), z.union([z.boolean(), z.string(), z.null()]));
export type Checklist = z.infer<typeof checklistSchema>;

/** Value of one item or stamp on the checklist DTO. */
export const checklistKey = (phase: Phase, item: string) => `${phase}${camel(item)}`;

export const consumableSchema = z.object({
  id: z.number(),
  surgeryId: z.number(),
  name: z.string(),
  quantity: z.number(),
  unitPricePaise: money,
  totalPaise: money,
  isImplant: z.boolean(),
  lotNumber: text,
  notes: text,
  charged: z.boolean(),
  addedByName: text,
  addedAt: z.string(),
});
export type Consumable = z.infer<typeof consumableSchema>;

export const roundVitalsSchema = z.object({
  temp: z.number().nullable().optional(),
  bp: z.string().nullable().optional(),
  pulse: z.number().nullable().optional(),
  spo2: z.number().nullable().optional(),
  painScore: z.number().nullable().optional(),
});

export const postOpRoundSchema = z.object({
  id: z.number(),
  surgeryId: z.number(),
  recordedAt: z.string(),
  recordedByName: z.string(),
  vitals: roundVitalsSchema.nullable(),
  woundStatus: text,
  drainOutputMl: z.number().nullable(),
  urineOutputMl: z.number().nullable(),
  painManagement: text,
  notes: text,
});
export type PostOpRound = z.infer<typeof postOpRoundSchema>;

export const surgeryDetailSchema = z.object({
  surgery: surgerySchema,
  checklist: checklistSchema,
  consumables: z.array(consumableSchema),
  rounds: z.array(postOpRoundSchema),
  bloodRequests: z.array(bloodRequestSchema),
  charges: z.array(visitChargeSchema).nullable(),
  warnings: z.array(z.string()),
});
export type SurgeryDetail = z.infer<typeof surgeryDetailSchema>;

export const otDashboardSchema = z.object({
  date: z.string(),
  surgeries: z.array(surgerySchema),
  alerts: z.array(z.object({ kind: z.string(), surgeryId: z.number(), message: z.string() })),
});

export const otSettingsSchema = z.object({
  enabled: z.boolean(),
  safetyChecklistRequired: z.boolean(),
  procedureList: z.array(z.string()),
  defaultAnesthesia: z.record(z.string(), z.string()),
  reportHoursBefore: z.number(),
  npoHours: z.number(),
  crossmatchForSurgery: z.boolean(),
});
export type OtSettings = z.infer<typeof otSettingsSchema>;

export const consentScanSchema = z
  .object({ mime: z.string(), data: z.string(), uploadedAt: z.string(), uploadedByName: z.string() })
  .nullable();

export type SurgeryFilter = { from?: string; to?: string; status?: string; otRoomId?: number; visitId?: number };
