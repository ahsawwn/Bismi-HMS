import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  opdVitalsRequirementSchema,
  vitalsThresholdsSchema,
  visitVitalsSchema,
  type OpdVitalsRequirement,
  type VitalsThresholds,
  type VisitVitals,
} from "../schemas/opdVitalsSchema";

/** This visit's OPD vitals, newest first. Nurses record them on the phone. */
export function getVisitVitals(visitId: number) {
  return apiCall("GET", "/get_visit_vitals", { visitId }, z.array(visitVitalsSchema));
}

/** Informational abnormal-vitals bands (hospital-tunable, never blocking). */
export function getVitalsThresholds(): Promise<VitalsThresholds> {
  return apiCall("GET", "/get_vitals_thresholds", {}, vitalsThresholdsSchema);
}

/** Whether completing an OPD/walk-in-lab consult needs vitals first. */
export function getOpdVitalsRequirement(): Promise<OpdVitalsRequirement> {
  return apiCall("GET", "/get_opd_vitals_requirement", {}, opdVitalsRequirementSchema);
}

/** A doctor recording vitals directly from the consult page, same as a nurse. */
export function recordOpdVitals(visitId: number, vitals: Record<string, unknown>): Promise<VisitVitals> {
  return apiCall("POST", "/record_opd_vitals", { visitId, vitals }, visitVitalsSchema);
}
