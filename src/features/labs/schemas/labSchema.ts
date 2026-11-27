import { z } from "zod";

import {
  idSchema,
  moneyPaiseSchema,
  quantitySchema,
} from "@/shared/schemas/primitives";

export const LAB_STATUSES = ["ordered", "in_progress", "completed", "cancelled"] as const;

export const labTestSchema = z.object({
  id: idSchema,
  name: z.string().min(1).max(100),
  category: z.string().max(100).nullable(),
  sampleType: z.string().max(100).nullable(),
  pricePaise: moneyPaiseSchema,
  referenceRange: z.string().max(200).nullable(),
  unit: z.string().max(100).nullable(),
  active: z.boolean(),
  createdAt: z.string(),
});

export type LabTest = z.infer<typeof labTestSchema>;

const labTestFields = {
  name: z.string().min(1).max(100),
  category: z.string().max(100).nullable(),
  sampleType: z.string().max(100).nullable(),
  pricePaise: moneyPaiseSchema,
  referenceRange: z.string().max(200).nullable(),
  unit: z.string().max(100).nullable(),
};

export const createLabTestSchema = z.object(labTestFields);
export const updateLabTestSchema = createLabTestSchema.extend({ active: z.boolean() });
export type CreateLabTestInput = z.infer<typeof createLabTestSchema>;
export type UpdateLabTestInput = z.infer<typeof updateLabTestSchema>;

export const labOrderItemSchema = z.object({
  id: idSchema,
  labOrderId: idSchema,
  labTestId: idSchema,
  testName: z.string(),
  pricePaise: moneyPaiseSchema,
  resultValue: z.string().max(1000).nullable(),
  resultNotes: z.string().max(1000).nullable(),
  completedAt: z.string().nullable(),
  refusedAt: z.string().nullable(),
  refusedReason: z.string().max(500).nullable(),
});

export const labOrderSchema = z.object({
  id: idSchema,
  visitId: idSchema,
  patientId: idSchema.nullable(),
  patientName: z.string().nullable(),
  status: z.enum(LAB_STATUSES),
  orderedAt: z.string(),
  completedAt: z.string().nullable(),
  notes: z.string().nullable(),
  items: z.array(labOrderItemSchema),
});

export const labOrderSummarySchema = labOrderSchema
  .omit({ items: true, notes: true })
  .extend({ testCount: quantitySchema });

export type LabOrder = z.infer<typeof labOrderSchema>;
export type LabOrderItem = z.infer<typeof labOrderItemSchema>;
export type LabOrderSummary = z.infer<typeof labOrderSummarySchema>;

export const createLabOrderSchema = z.object({
  visitId: idSchema,
  testIds: z.array(idSchema).min(1).max(100),
  notes: z.string().max(500).nullable(),
});

export const setLabOrderStatusSchema = z.object({
  status: z.enum(LAB_STATUSES),
});

export const recordLabResultSchema = z.object({
  resultValue: z.string().max(1000).nullable(),
  resultNotes: z.string().max(1000).nullable(),
});

export const refuseLabItemSchema = z.object({
  reason: z.string().trim().min(1).max(500),
});

export type CreateLabOrderInput = z.infer<typeof createLabOrderSchema>;
export type SetLabOrderStatusInput = z.infer<typeof setLabOrderStatusSchema>;
export type RecordLabResultInput = z.infer<typeof recordLabResultSchema>;
export type RefuseLabItemInput = z.infer<typeof refuseLabItemSchema>;
