import { apiCall } from "@/shared/lib/api";
import {
  labIntakeResultSchema,
  labIntakeSchema,
  type LabIntakeInput,
  type LabIntakeResult,
} from "../schemas/labIntakeSchema";

/** Registers the patient, orders the tests and hands billing to reception. */
export function createLabIntake(input: LabIntakeInput): Promise<LabIntakeResult> {
  return apiCall(
    "POST",
    "/create_lab_intake",
    { input: labIntakeSchema.parse(input) },
    labIntakeResultSchema,
  );
}
