import type { Consultation, SaveConsultationInput } from "../schemas/consultationSchema";

export function fromConsultation(c: Consultation | null | undefined, visitId: number, doctorId: number): SaveConsultationInput {
  return {
    visitId,
    doctorId,
    chiefComplaints: c?.chiefComplaints ?? null,
    examinationNotes: c?.examinationNotes ?? null,
    diagnosis: c?.diagnosis ?? null,
    advice: c?.advice ?? null,
    followUpOn: c?.followUpOn ?? null,
    complete: false,
  };
}

export const trimOrNull = (value: string | null) => value?.trim() || null;

