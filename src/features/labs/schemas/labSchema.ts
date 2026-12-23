import { z } from "zod";

import {
  idSchema,
  moneyPaiseSchema,
  quantitySchema,
} from "@/shared/schemas/primitives";

export const LAB_STATUSES = ["ordered", "in_progress", "completed", "cancelled"] as const;
export const RESULT_TYPES = ["numeric", "text", "positive_negative"] as const;
export const RANGE_GENDERS = ["male", "female", "other"] as const;

/** Structured reference range; ages are stored in months. */
export const labReferenceRangeSchema = z.object({
  id: z.number().int().optional(),
  labTestId: z.number().int().optional(),
  gender: z.enum(RANGE_GENDERS).nullable(),
  ageMinMonths: z.number().int().min(0).nullable(),
  ageMaxMonths: z.number().int().min(0).nullable(),
  minValue: z.number().nullable(),
  maxValue: z.number().nullable(),
  textRange: z.string().max(200).nullable(),
  unit: z.string().max(100).nullable(),
  notes: z.string().max(200).nullable(),
  sortOrder: z.number().int().optional(),
  criticalLow: z.number().nullable(),
  criticalHigh: z.number().nullable(),
});
export type LabReferenceRange = z.infer<typeof labReferenceRangeSchema>;

export const TEST_VISIBILITIES = ["all", "lab_only"] as const;

export const labTestSchema = z.object({
  id: idSchema,
  name: z.string().min(1).max(100),
  category: z.string().max(100).nullable(),
  sampleType: z.string().max(100).nullable(),
  /** Omitted for lab/doctor so billing amounts never reach their clients. */
  pricePaise: moneyPaiseSchema.nullable().optional(),
  referenceRange: z.string().max(200).nullable(),
  unit: z.string().max(100).nullable(),
  active: z.boolean(),
  createdAt: z.string(),
  code: z.string().nullable(),
  formula: z.string().nullable(),
  resultType: z.enum(RESULT_TYPES),
  /** Order items using the test, and how many carry a result (code/type lock). */
  orderCount: z.number().int().min(0).default(0),
  resultCount: z.number().int().min(0).default(0),
  /** `lab_only`: a referral test the lab adds itself; never in desk/doctor pickers. */
  visibility: z.enum(TEST_VISIBILITIES).default("all"),
  /** Performed at an external lab (IDC) vs in-house. Independent of `visibility` --
   *  a badge/filter only, never hides the test from ordering. */
  isExternal: z.boolean().default(false),
  ranges: z.array(labReferenceRangeSchema).default([]),
});

export type LabTest = z.infer<typeof labTestSchema>;

export const BULK_ACTIONS = [
  "set_price",
  "adjust_price",
  "set_category",
  "deactivate",
  "activate",
  "mark_in_house",
  "mark_external",
] as const;
export const bulkLabTestUpdateSchema = z.object({
  testIds: z.array(idSchema).min(1).max(500),
  action: z.enum(BULK_ACTIONS),
  pricePaise: moneyPaiseSchema.nullable().optional(),
  percent: z.number().int().min(-90).max(500).nullable().optional(),
  category: z.string().max(100).nullable().optional(),
});
export type BulkLabTestUpdate = z.infer<typeof bulkLabTestUpdateSchema>;
export const bulkLabTestResultSchema = z.object({ updated: z.number().int() });
export const labSeedResultSchema = z.object({
  testsAdded: z.number().int(),
  profilesAdded: z.number().int(),
  duplicatesSkipped: z.number().int(),
});
export type LabSeedResult = z.infer<typeof labSeedResultSchema>;

const labTestFields = {
  name: z.string().min(1).max(100),
  category: z.string().max(100).nullable(),
  sampleType: z.string().max(100).nullable(),
  pricePaise: moneyPaiseSchema,
  referenceRange: z.string().max(200).nullable(),
  unit: z.string().max(100).nullable(),
  code: z
    .string()
    .max(20)
    .regex(/^[A-Za-z0-9_-]*$/, "Letters, digits, - and _ only")
    .nullable(),
  formula: z.string().max(500).nullable(),
  resultType: z.enum(RESULT_TYPES),
  visibility: z.enum(TEST_VISIBILITIES),
  isExternal: z.boolean(),
  ranges: z.array(labReferenceRangeSchema).max(30),
};

export const createLabTestSchema = z.object(labTestFields);
export const updateLabTestSchema = createLabTestSchema.extend({ active: z.boolean() });
export type CreateLabTestInput = z.infer<typeof createLabTestSchema>;
export type UpdateLabTestInput = z.infer<typeof updateLabTestSchema>;

export const setLabTestPriceSchema = z.object({ pricePaise: moneyPaiseSchema });
export type SetLabTestPriceInput = z.infer<typeof setLabTestPriceSchema>;

/** A profile is a named panel that expands into its member tests when ordered. */
export const labProfileSchema = z.object({
  id: idSchema,
  name: z.string().min(1).max(100),
  code: z.string().max(30).nullable().optional(),
  description: z.string().max(500).nullable(),
  category: z.string().max(100).nullable(),
  sampleType: z.string().max(100).nullable(),
  active: z.boolean(),
  createdAt: z.string(),
  testIds: z.array(idSchema),
  testCount: quantitySchema,
  pricePaise: moneyPaiseSchema.nullable().optional(),
});
export type LabProfile = z.infer<typeof labProfileSchema>;

const labProfileFields = {
  name: z.string().trim().min(1).max(100),
  code: z.string().max(30).nullable(),
  description: z.string().max(500).nullable(),
  category: z.string().max(100).nullable(),
  sampleType: z.string().max(100).nullable(),
  pricePaise: moneyPaiseSchema,
  testIds: z.array(idSchema).min(2, "Pick at least two tests").max(100),
};
export const createLabProfileSchema = z.object(labProfileFields);
export const updateLabProfileSchema = createLabProfileSchema.extend({ active: z.boolean() });
export type CreateLabProfileInput = z.infer<typeof createLabProfileSchema>;
export type UpdateLabProfileInput = z.infer<typeof updateLabProfileSchema>;

export const labOrderItemSchema = z.object({
  id: idSchema,
  labOrderId: idSchema,
  labTestId: idSchema,
  testName: z.string(),
  pricePaise: moneyPaiseSchema.nullable().optional(),
  resultValue: z.string().max(1000).nullable(),
  resultNotes: z.string().max(1000).nullable(),
  completedAt: z.string().nullable(),
  refusedAt: z.string().nullable(),
  refusedReason: z.string().max(500).nullable(),
  orderedViaProfileId: z.number().nullable().optional(),
  resultType: z.enum(RESULT_TYPES).default("numeric"),
  autoComputed: z.boolean().default(false),
  isCalculated: z.boolean().default(false),
  referenceRange: labReferenceRangeSchema.nullable().optional(),
  pendingInputs: z.array(z.string()).default([]),
  isCritical: z.boolean().default(false),
  manualOverrideReason: z.string().nullable().optional(),
  manualOverrideBy: z.number().nullable().optional(),
  manualOverrideByName: z.string().nullable().optional(),
  manualOverrideAt: z.string().nullable().optional(),
});

export const labOrderSchema = z.object({
  id: idSchema,
  visitId: idSchema,
  patientId: idSchema.nullable(),
  patientName: z.string().nullable(),
  patientCnic: z.string().nullable(),
  doctorName: z.string().nullable(),
  tokenLabel: z.string().nullable(),
  status: z.enum(LAB_STATUSES),
  orderedAt: z.string(),
  completedAt: z.string().nullable(),
  notes: z.string().nullable(),
  /** Sent out to the external lab (IDC) from the lab's referral flow. */
  isReferral: z.boolean().default(false),
  referralSharedAt: z.string().nullable().optional(),
  items: z.array(labOrderItemSchema),
});

export const labOrderSummarySchema = labOrderSchema
  .omit({ items: true, notes: true })
  .extend({ testCount: quantitySchema });

export type LabOrder = z.infer<typeof labOrderSchema>;
export type LabOrderItem = z.infer<typeof labOrderItemSchema>;
export type LabOrderSummary = z.infer<typeof labOrderSummarySchema>;

export const createLabOrderSchema = z
  .object({
    visitId: idSchema,
    testIds: z.array(idSchema).max(100).optional(),
    profileIds: z.array(idSchema).max(50).optional(),
    notes: z.string().max(500).nullable(),
  })
  .refine((value) => (value.testIds?.length ?? 0) + (value.profileIds?.length ?? 0) > 0, {
    message: "Select at least one test or profile",
    path: ["testIds"],
  });

export const setLabOrderStatusSchema = z.object({
  status: z.enum(LAB_STATUSES),
});

export const recordLabResultSchema = z.object({
  resultValue: z.string().max(1000).nullable(),
  resultNotes: z.string().max(1000).nullable(),
  manualOverride: z.boolean(),
  manualReason: z.string().max(500).nullable().optional(),
});

export const refuseLabItemSchema = z.object({
  reason: z.string().trim().min(1).max(500),
});

export type CreateLabOrderInput = z.infer<typeof createLabOrderSchema>;
export type SetLabOrderStatusInput = z.infer<typeof setLabOrderStatusSchema>;
export type RecordLabResultInput = z.infer<typeof recordLabResultSchema>;
export type RefuseLabItemInput = z.infer<typeof refuseLabItemSchema>;
