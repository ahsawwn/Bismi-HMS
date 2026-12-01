import { apiCall } from "@/shared/lib/api";
import {
  newReceptionVisitInputSchema,
  receptionVisitResultSchema,
  type NewReceptionVisitInput,
  type ReceptionVisitResult,
} from "../schemas/receptionSchema";

/** Registers the patient if new, the visit and its token in one transaction. */
export function createReceptionVisit(
  input: NewReceptionVisitInput,
): Promise<ReceptionVisitResult> {
  return apiCall(
    "POST",
    "/create_reception_visit",
    { input: newReceptionVisitInputSchema.parse(input) },
    receptionVisitResultSchema,
  );
}
