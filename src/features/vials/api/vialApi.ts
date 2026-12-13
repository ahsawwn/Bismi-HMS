import { z } from "zod";

import { apiCall } from "@/shared/lib/api";

export const vialTypeSchema = z.object({
  id: z.number(),
  code: z.string(),
  name: z.string(),
  capColor: z.string().nullable(),
  defaultVolumeMl: z.number().nullable(),
  commonUses: z.string().nullable(),
  active: z.boolean(),
  sortOrder: z.number(),
});
export type VialType = z.infer<typeof vialTypeSchema>;
export type SaveVialTypeInput = Omit<VialType, "id">;

export const testVialSchema = z.object({
  vialTypeId: z.number(),
  vialTypeName: z.string(),
  capColor: z.string().nullable(),
  volumeMl: z.number(),
  quantity: z.number(),
  notes: z.string().nullable(),
});
export type TestVial = z.infer<typeof testVialSchema>;

export const visitVialSchema = z.object({
  id: z.number(),
  visitId: z.number(),
  vialTypeId: z.number(),
  vialTypeName: z.string(),
  capColor: z.string().nullable(),
  barcode: z.string(),
  volumeMl: z.number().nullable(),
  collectedAt: z.string(),
  collectedByName: z.string().nullable(),
  status: z.enum(["collected", "dispatched_external", "received_lab", "rejected"]),
  rejectionReason: z.string().nullable(),
  referral: z.boolean(),
  labOrderItemIds: z.array(z.number()),
  testNames: z.array(z.string()),
});
export type VisitVial = z.infer<typeof visitVialSchema>;

export const requirementsSchema = z.object({
  visitId: z.number(),
  barcodeRequired: z.boolean(),
  required: z.array(
    z.object({
      vialType: vialTypeSchema,
      referral: z.boolean(),
      quantity: z.number(),
      volumeMl: z.number(),
      testNames: z.array(z.string()),
      collected: z.number(),
    }),
  ),
  collected: z.array(visitVialSchema),
  unconfiguredTests: z.array(z.string()),
});
export type CollectionRequirements = z.infer<typeof requirementsSchema>;
export interface CollectVialInput {
  vialTypeId: number;
  referral: boolean;
  barcode?: string;
}

export const dispatchSchema = z.object({
  id: z.number(),
  labName: z.string(),
  status: z.enum(["dispatched", "received", "cancelled"]),
  dispatchedAt: z.string(),
  dispatchedByName: z.string().nullable(),
  notes: z.string().nullable(),
  receivedAt: z.string().nullable(),
  receiptNumber: z.string().nullable(),
  /** Money: absent for the lab. */
  costPaise: z.number().nullable(),
  expectedCostPaise: z.number().nullable(),
  paid: z.boolean(),
  vials: z.array(
    z.object({
      visitVialId: z.number(),
      visitId: z.number(),
      barcode: z.string(),
      vialTypeName: z.string(),
      patientName: z.string().nullable(),
      testNames: z.array(z.string()),
    }),
  ),
});
export type ExternalDispatch = z.infer<typeof dispatchSchema>;

export const externalCostSchema = z.object({
  labTestId: z.number(),
  code: z.string().nullable(),
  name: z.string(),
  externalCostPaise: z.number(),
});
export type ExternalCost = z.infer<typeof externalCostSchema>;

export const listVialTypes = (includeInactive = false) =>
  apiCall("GET", "/list_vial_types", { includeInactive }, z.array(vialTypeSchema));
export const saveVialType = (id: number | null, input: SaveVialTypeInput) =>
  apiCall("POST", "/save_vial_type", { id: id ?? undefined, input }, vialTypeSchema);
export const getLabTestVials = (labTestId: number) =>
  apiCall("GET", "/get_lab_test_vials", { labTestId }, z.array(testVialSchema));
export const setLabTestVials = (labTestId: number, vials: TestVial[]) =>
  apiCall("POST", "/set_lab_test_vials", { labTestId, vials }, z.array(testVialSchema));
export const getVialRequirements = (visitId: number) =>
  apiCall("GET", "/get_vial_requirements", { visitId }, requirementsSchema);
export const recordVialCollection = (visitId: number, vials: CollectVialInput[]) =>
  apiCall("POST", "/record_vial_collection", { input: { visitId, vials } }, requirementsSchema);
export const rejectVial = (id: number, reason: string) =>
  apiCall("POST", "/reject_vial", { id, reason }, visitVialSchema);
export const listVialsAwaitingDispatch = () =>
  apiCall("GET", "/list_vials_awaiting_dispatch", undefined, z.array(visitVialSchema));
export const listExternalDispatches = (status?: string) =>
  apiCall("GET", "/list_external_dispatches", { status }, z.array(dispatchSchema));
export const createExternalDispatch = (visitVialIds: number[], notes: string | null) =>
  apiCall("POST", "/create_external_dispatch", { input: { visitVialIds, notes } }, dispatchSchema);
export const markDispatchReceived = (id: number) =>
  apiCall("POST", "/mark_dispatch_received", { id }, dispatchSchema);
export const cancelExternalDispatch = (id: number) =>
  apiCall("POST", "/cancel_external_dispatch", { id }, dispatchSchema);
export const recordDispatchPayment = (id: number, costPaise: number, receiptNumber: string | null) =>
  apiCall("POST", "/record_dispatch_payment", { id, input: { costPaise, receiptNumber } }, dispatchSchema);
export const listLabExternalCosts = () =>
  apiCall("GET", "/list_lab_external_costs", undefined, z.array(externalCostSchema));
export const setLabTestExternalCost = (labTestId: number, externalCostPaise: number) =>
  apiCall("POST", "/set_lab_test_external_cost", { labTestId, externalCostPaise }, z.null());
