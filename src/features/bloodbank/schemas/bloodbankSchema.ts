import { z } from "zod";

export const BLOOD_GROUPS = ["A+", "A-", "B+", "B-", "AB+", "AB-", "O+", "O-"] as const;
export const COMPONENTS = ["whole", "prbc", "ffp", "platelets", "cryo"] as const;
export const URGENCIES = ["routine", "urgent", "emergency"] as const;
export const METHODS = ["immediate_spin", "gel_card", "tube", "iAT"] as const;
export const RESULTS = ["compatible", "incompatible", "inconclusive"] as const;

export const bloodGroupSchema = z.enum(BLOOD_GROUPS);
export const componentSchema = z.enum(COMPONENTS);

export const bloodUnitSchema = z.object({
  id: z.number(),
  bagNumber: z.string(),
  bloodGroup: z.string(),
  component: z.string(),
  collectedOn: z.string(),
  expiryOn: z.string(),
  status: z.string(),
  sourceBloodBank: z.string().nullable(),
  sourceRef: z.string().nullable(),
  receivedAt: z.string(),
  receivedByName: z.string().nullable(),
  /** Null for roles without finance access. */
  costPaise: z.number().int().nullable(),
  notes: z.string().nullable(),
  statusChangedAt: z.string().nullable(),
  statusReason: z.string().nullable(),
  daysToExpiry: z.number(),
});
export type BloodUnit = z.infer<typeof bloodUnitSchema>;

export const bloodRequestSchema = z.object({
  id: z.number(),
  visitId: z.number(),
  patientId: z.number().nullable(),
  patientName: z.string(),
  patientBloodGroup: z.string().nullable(),
  tokenLabel: z.string().nullable(),
  requestedByName: z.string(),
  requestedAt: z.string(),
  component: z.string(),
  unitsRequested: z.number(),
  urgency: z.string(),
  indication: z.string().nullable(),
  status: z.string(),
  notes: z.string().nullable(),
  closedAt: z.string().nullable(),
  closeReason: z.string().nullable(),
  matchedCount: z.number(),
  verifiedCount: z.number(),
  issuedCount: z.number(),
  transfusedCount: z.number(),
});
export type BloodRequest = z.infer<typeof bloodRequestSchema>;

export const crossMatchSchema = z.object({
  id: z.number(),
  bloodRequestId: z.number(),
  bloodUnitId: z.number(),
  bagNumber: z.string(),
  unitBloodGroup: z.string(),
  component: z.string(),
  expiryOn: z.string(),
  unitStatus: z.string(),
  patientBloodGroup: z.string(),
  compatibility: z.string(),
  method: z.string().nullable(),
  crossMatchedAt: z.string(),
  crossMatchedBy: z.number(),
  crossMatchedByName: z.string(),
  verifiedByName: z.string().nullable(),
  verifiedAt: z.string().nullable(),
  notes: z.string().nullable(),
  releasedAt: z.string().nullable(),
  transfusionId: z.number().nullable(),
  patientHb: z.number().nullable(),
  donorHb: z.number().nullable(),
  /** "lab_result", "manual" or "missing". */
  patientHbSource: z.string().nullable(),
  patientHbSourceRef: z.string().nullable(),
});
export type CrossMatch = z.infer<typeof crossMatchSchema>;

export const SCREENING_MARKERS = ["reactive", "non_reactive", "pending"] as const;
export const MP_MARKERS = ["positive", "negative", "pending"] as const;

export const donorScreeningSchema = z.object({
  bloodUnitId: z.number(),
  hb: z.number().nullable(),
  hbMethod: z.string().nullable(),
  hbsag: z.string().nullable(),
  antiHcv: z.string().nullable(),
  hiv: z.string().nullable(),
  typhidot: z.string().nullable(),
  vdrl: z.string().nullable(),
  mp: z.string().nullable(),
  screenedAt: z.string().nullable(),
  screenedByName: z.string().nullable(),
  notes: z.string().nullable(),
});
export type DonorScreening = z.infer<typeof donorScreeningSchema>;

const markerField = z.enum(SCREENING_MARKERS).nullable();
export const saveDonorScreeningSchema = z.object({
  bloodUnitId: z.number().int().positive(),
  hb: z.number().min(0).max(25).nullable(),
  hbMethod: z.string().trim().max(60).nullable(),
  hbsag: markerField,
  antiHcv: markerField,
  hiv: markerField,
  typhidot: markerField,
  vdrl: markerField,
  mp: z.enum(MP_MARKERS).nullable(),
  notes: z.string().trim().max(500).nullable(),
});
export type SaveDonorScreeningInput = z.infer<typeof saveDonorScreeningSchema>;

export const unitCandidateSchema = z.object({
  unit: bloodUnitSchema,
  compatible: z.boolean(),
  reason: z.string().nullable(),
});
export type UnitCandidate = z.infer<typeof unitCandidateSchema>;

export const matchCandidatesSchema = z.object({
  request: bloodRequestSchema,
  patientBloodGroup: z.string().nullable(),
  candidates: z.array(unitCandidateSchema),
});

export const vitalsSchema = z.object({
  temp: z.number().nullable().optional(),
  bp: z.string().nullable().optional(),
  pulse: z.number().nullable().optional(),
  spo2: z.number().nullable().optional(),
});
export type TransfusionVitals = z.infer<typeof vitalsSchema>;

export const transfusionSchema = z.object({
  id: z.number(),
  crossMatchId: z.number(),
  bloodRequestId: z.number(),
  visitId: z.number(),
  patientName: z.string(),
  bagNumber: z.string(),
  bloodGroup: z.string(),
  component: z.string(),
  startedAt: z.string(),
  endedAt: z.string().nullable(),
  startedByName: z.string(),
  endedByName: z.string().nullable(),
  preVitals: vitalsSchema.nullable(),
  postVitals: vitalsSchema.nullable(),
  reaction: z.string().nullable(),
  reactionDetails: z.string().nullable(),
  unitsGiven: z.number(),
  notes: z.string().nullable(),
  reviewedByName: z.string().nullable(),
  reviewedAt: z.string().nullable(),
  reviewNotes: z.string().nullable(),
});
export type Transfusion = z.infer<typeof transfusionSchema>;

export const settingsSchema = z.object({
  enabled: z.boolean(),
  expiryWarningDays: z.number(),
  requireSecondVerification: z.boolean(),
  lowStockThreshold: z.number(),
  requireReactionReview: z.boolean(),
});
export type BloodBankSettings = z.infer<typeof settingsSchema>;

export const inventoryCellSchema = z.object({
  bloodGroup: z.string(),
  component: z.string(),
  status: z.string(),
  count: z.number(),
});
export type InventoryCell = z.infer<typeof inventoryCellSchema>;

export const dashboardSchema = z.object({
  inventory: z.array(inventoryCellSchema),
  expiring: z.array(bloodUnitSchema),
  lowStock: z.array(z.object({ bloodGroup: z.string(), available: z.number() })),
  activeRequests: z.number(),
  urgentRequests: z.number(),
  receivedToday: z.number(),
  issuedToday: z.number(),
  transfusedToday: z.number(),
  settings: settingsSchema,
});
export type BloodDashboard = z.infer<typeof dashboardSchema>;

export const visitBloodSchema = z.object({
  requests: z.array(bloodRequestSchema),
  crossMatches: z.array(crossMatchSchema),
  transfusions: z.array(transfusionSchema),
});
export type VisitBlood = z.infer<typeof visitBloodSchema>;

// ===== Form inputs =====

export const receiveUnitRowSchema = z.object({
  bagNumber: z.string().trim().min(1, "Bag number is required").max(60),
  bloodGroup: bloodGroupSchema,
  component: componentSchema,
  collectedOn: z.string().min(1, "Collection date is required"),
  expiryOn: z.string().nullable(),
  costPaise: z.number().int().min(0).nullable(),
  notes: z.string().max(500),
});

export const receiveUnitsSchema = z.object({
  sourceBloodBank: z.string().trim().max(120),
  sourceRef: z.string().trim().max(120),
  units: z.array(receiveUnitRowSchema).min(1).max(100),
});
export type ReceiveUnitsInput = z.infer<typeof receiveUnitsSchema>;

export const createRequestSchema = z.object({
  visitId: z.number().int().positive(),
  component: componentSchema,
  unitsRequested: z.number().int().min(1, "At least 1 unit").max(10, "At most 10 units"),
  urgency: z.enum(URGENCIES),
  indication: z.string().trim().max(200),
  notes: z.string().trim().max(500),
});
export type CreateRequestInput = z.infer<typeof createRequestSchema>;

export const reasonSchema = z.object({
  reason: z.string().trim().min(1, "A reason is required").max(500),
});
export type ReasonInput = z.infer<typeof reasonSchema>;

export interface MatchUnitsInput {
  requestId: number;
  units: { unitId: number; result: (typeof RESULTS)[number]; notes?: string | null }[];
  method: (typeof METHODS)[number];
  patientBloodGroup: string | null;
}

export interface UnitFilter {
  bloodGroup?: string | null;
  component?: string | null;
  status?: string | null;
  expiryFrom?: string | null;
  expiryTo?: string | null;
}

export interface TransfusionFilter {
  from?: string | null;
  to?: string | null;
  reactionOnly?: boolean;
  unreviewedOnly?: boolean;
}
