import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  createLabOrderSchema,
  createLabTestSchema,
  labOrderItemSchema,
  labOrderSchema,
  labOrderSummarySchema,
  labTestSchema,
  recordLabResultSchema,
  setLabOrderStatusSchema,
  updateLabTestSchema,
  type CreateLabOrderInput,
  type CreateLabTestInput,
  type LabOrder,
  type LabOrderItem,
  type LabOrderSummary,
  type LabTest,
  type RecordLabResultInput,
  type SetLabOrderStatusInput,
  type UpdateLabTestInput,
} from "../schemas/labSchema";

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new Error(result.error.message);
  return result.data;
}

const testsSchema = z.array(labTestSchema);
const ordersSchema = z.array(labOrderSchema);
const summariesSchema = z.array(labOrderSummarySchema);

export async function listLabTests(): Promise<LabTest[]> {
  return testsSchema.parse(await call("list_lab_tests"));
}

export async function createLabTest(input: CreateLabTestInput): Promise<LabTest> {
  return labTestSchema.parse(
    await call("create_lab_test", { input: createLabTestSchema.parse(input) })
  );
}

export async function updateLabTest(id: number, input: UpdateLabTestInput): Promise<LabTest> {
  return labTestSchema.parse(
    await call("update_lab_test", { id, input: updateLabTestSchema.parse(input) })
  );
}

export async function listLabOrders(): Promise<LabOrderSummary[]> {
  return summariesSchema.parse(await call("list_lab_orders"));
}

export async function listVisitLabOrders(visitId: number): Promise<LabOrder[]> {
  return ordersSchema.parse(await call("list_visit_lab_orders", { visitId }));
}

export async function listPatientLabOrders(patientId: number): Promise<LabOrder[]> {
  return ordersSchema.parse(await call("list_patient_lab_orders", { patientId }));
}

export async function getLabOrder(id: number): Promise<LabOrder> {
  return labOrderSchema.parse(await call("get_lab_order", { id }));
}

export async function createLabOrder(input: CreateLabOrderInput): Promise<LabOrder> {
  return labOrderSchema.parse(
    await call("create_lab_order", { input: createLabOrderSchema.parse(input) })
  );
}

export async function setLabOrderStatus(
  id: number,
  input: SetLabOrderStatusInput
): Promise<LabOrder> {
  return labOrderSchema.parse(
    await call("set_lab_order_status", { id, input: setLabOrderStatusSchema.parse(input) })
  );
}

export async function recordLabResult(
  id: number,
  input: RecordLabResultInput
): Promise<LabOrderItem> {
  return labOrderItemSchema.parse(
    await call("record_lab_result", { id, input: recordLabResultSchema.parse(input) })
  );
}
