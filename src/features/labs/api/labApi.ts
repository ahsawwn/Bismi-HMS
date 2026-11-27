import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  createLabOrderSchema,
  createLabTestSchema,
  labOrderItemSchema,
  labOrderSchema,
  labOrderSummarySchema,
  labTestSchema,
  recordLabResultSchema,
  refuseLabItemSchema,
  setLabOrderStatusSchema,
  updateLabTestSchema,
  type CreateLabOrderInput,
  type CreateLabTestInput,
  type LabOrder,
  type LabOrderItem,
  type LabOrderSummary,
  type LabTest,
  type RecordLabResultInput,
  type RefuseLabItemInput,
  type SetLabOrderStatusInput,
  type UpdateLabTestInput,
} from "../schemas/labSchema";

const testsSchema = z.array(labTestSchema);
const ordersSchema = z.array(labOrderSchema);
const summariesSchema = z.array(labOrderSummarySchema);

export function listLabTests(): Promise<LabTest[]> {
  return apiCall("GET", "/list_lab_tests", undefined, testsSchema);
}

export function createLabTest(input: CreateLabTestInput): Promise<LabTest> {
  return apiCall("POST", "/create_lab_test", { input: createLabTestSchema.parse(input) }, labTestSchema);
}

export function updateLabTest(id: number, input: UpdateLabTestInput): Promise<LabTest> {
  return apiCall(
    "POST",
    "/update_lab_test",
    { id, input: updateLabTestSchema.parse(input) },
    labTestSchema,
  );
}

export function listLabOrders(): Promise<LabOrderSummary[]> {
  return apiCall("GET", "/list_lab_orders", undefined, summariesSchema);
}

export function listVisitLabOrders(visitId: number): Promise<LabOrder[]> {
  return apiCall("GET", "/list_visit_lab_orders", { visitId }, ordersSchema);
}

export function listPatientLabOrders(patientId: number): Promise<LabOrder[]> {
  return apiCall("GET", "/list_patient_lab_orders", { patientId }, ordersSchema);
}

export function getLabOrder(id: number): Promise<LabOrder> {
  return apiCall("GET", "/get_lab_order", { id }, labOrderSchema);
}

export function createLabOrder(input: CreateLabOrderInput): Promise<LabOrder> {
  return apiCall(
    "POST",
    "/create_lab_order",
    { input: createLabOrderSchema.parse(input) },
    labOrderSchema,
  );
}

export function setLabOrderStatus(
  id: number,
  input: SetLabOrderStatusInput,
): Promise<LabOrder> {
  return apiCall(
    "POST",
    "/set_lab_order_status",
    { id, input: setLabOrderStatusSchema.parse(input) },
    labOrderSchema,
  );
}

export function recordLabResult(
  id: number,
  input: RecordLabResultInput,
): Promise<LabOrderItem> {
  return apiCall(
    "POST",
    "/record_lab_result",
    { id, input: recordLabResultSchema.parse(input) },
    labOrderItemSchema,
  );
}

export function refuseLabItem(
  id: number,
  input: RefuseLabItemInput,
): Promise<LabOrderItem> {
  return apiCall(
    "POST",
    "/refuse_lab_item",
    { id, input: refuseLabItemSchema.parse(input) },
    labOrderItemSchema,
  );
}
