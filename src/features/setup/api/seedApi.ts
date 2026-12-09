import { apiCall } from "@/shared/lib/api";
import { seedStatusSchema, seedSummarySchema } from "../schemas/seedSchema";

/** Admin only. What the Bismi seed would create and whether it may still run. */
export function getSeedStatus() {
  return apiCall("GET", "/get_seed_status", undefined, seedStatusSchema);
}

/** Admin only; the server refuses (`SEED_REFUSED`) unless the install is fresh. */
export function seedBismiDefaults() {
  return apiCall("POST", "/seed_bismi_defaults", {}, seedSummarySchema);
}
