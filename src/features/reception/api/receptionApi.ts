import { apiCall } from "@/shared/lib/api";
import {
  newReceptionVisitInputSchema,
  receptionVisitBodySchema,
  receptionVisitResultSchema,
  type NewReceptionVisitInput,
  type ReceptionVisitResult,
} from "../schemas/receptionSchema";

/** Registers the visit and issues its queue token in one server transaction. */
export function createReceptionVisit(
  input: NewReceptionVisitInput,
): Promise<ReceptionVisitResult> {
  const values = newReceptionVisitInputSchema.parse(input);
  const body = receptionVisitBodySchema.parse({
    input: {
      patient_id: values.patientId,
      doctor_id: values.doctorId,
      notes: values.notes,
    },
  });
  return apiCall("POST", "/create_reception_visit", body, receptionVisitResultSchema);
}
