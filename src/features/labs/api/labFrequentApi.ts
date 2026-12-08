import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import { idSchema } from "@/shared/schemas/primitives";

export const frequentLabTestSchema = z.object({
  labTestId: idSchema,
  orderCount: z.number().int().nonnegative(),
});
export type FrequentLabTest = z.infer<typeof frequentLabTestSchema>;

/** The 20 tests ordered on their own most often this month. */
export function listFrequentLabTests() {
  return apiCall("GET", "/list_frequent_lab_tests", undefined, z.array(frequentLabTestSchema));
}
