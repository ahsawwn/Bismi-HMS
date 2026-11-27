import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  createChargeSchema,
  createVisitSchema,
  setVisitStatusSchema,
  visitChargeSchema,
  visitDetailSchema,
  visitSchema,
  type CreateChargeInput,
  type CreateVisitInput,
  type SetVisitStatusInput,
} from "../schemas/visitSchema";

export function listVisits(shiftId?: number) {
  return apiCall(
    "GET",
    "/list_visits",
    shiftId === undefined ? undefined : { shiftId },
    z.array(visitSchema),
  );
}

export function getVisit(id: number) {
  return apiCall("GET", "/get_visit", { id }, visitDetailSchema);
}

export function createVisit(input: CreateVisitInput) {
  return apiCall(
    "POST",
    "/create_visit",
    { input: createVisitSchema.parse(input) },
    visitSchema,
  );
}

export function setVisitStatus(id: number, input: SetVisitStatusInput) {
  return apiCall(
    "POST",
    "/set_visit_status",
    { id, input: setVisitStatusSchema.parse(input) },
    visitSchema,
  );
}

export function addVisitCharge(input: CreateChargeInput) {
  return apiCall(
    "POST",
    "/add_visit_charge",
    { input: createChargeSchema.parse(input) },
    visitChargeSchema,
  );
}

export function deleteVisitCharge(id: number) {
  return apiCall("POST", "/delete_visit_charge", { id }, z.boolean());
}

export function deleteVisit(id: number) {
  return apiCall("POST", "/delete_visit", { id }, z.boolean());
}
