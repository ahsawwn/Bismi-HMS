import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  bulkLabTestResultSchema,
  bulkLabTestUpdateSchema,
  labSeedResultSchema,
  type BulkLabTestUpdate,
  type LabSeedResult,
} from "../schemas/labSchema";

/** Admin-only; refused (`LAB_TEST_IN_USE`) once any order used the test. */
export function deleteLabTest(id: number): Promise<boolean> {
  return apiCall("POST", "/delete_lab_test", { id }, z.boolean());
}

/** Price actions are admin-only on the server; category/active for lab roles. */
export function bulkUpdateLabTests(input: BulkLabTestUpdate): Promise<{ updated: number }> {
  return apiCall(
    "POST",
    "/bulk_update_lab_tests",
    { input: bulkLabTestUpdateSchema.parse(input) },
    bulkLabTestResultSchema,
  );
}

/** Admin-only; existing codes and names are skipped. */
export function seedCommonLabTests(): Promise<LabSeedResult> {
  return apiCall("POST", "/seed_common_lab_tests", undefined, labSeedResultSchema);
}
