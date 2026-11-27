import { apiCall } from "@/shared/lib/api";
import {
  consultationSchema,
  printReadinessSchema,
  saveConsultationSchema,
  type Consultation,
  type PrintReadiness,
  type SaveConsultationInput,
} from "../schemas/consultationSchema";

export function getConsultation(visitId: number): Promise<Consultation | null> {
  return apiCall(
    "GET",
    "/get_consultation",
    { visitId },
    consultationSchema.nullable(),
  );
}

export function saveConsultation(input: SaveConsultationInput): Promise<Consultation> {
  return apiCall(
    "POST",
    "/save_consultation",
    { input: saveConsultationSchema.parse(input) },
    consultationSchema,
  );
}

export function getPrintReadiness(visitId: number): Promise<PrintReadiness> {
  return apiCall(
    "GET",
    "/get_print_readiness",
    { visitId },
    printReadinessSchema,
  );
}
