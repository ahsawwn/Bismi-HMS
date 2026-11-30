import { saveConsultationSchema, type Consultation, type SaveConsultationInput } from "../schemas/consultationSchema";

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

/** Form values → a validated save payload; blank text becomes `null`. */
export function toConsultationInput(
  values: SaveConsultationInput,
  visitId: number,
  doctorId: number,
  complete: boolean,
): SaveConsultationInput {
  return saveConsultationSchema.parse({
    ...values,
    visitId,
    doctorId,
    chiefComplaints: trimOrNull(values.chiefComplaints),
    examinationNotes: trimOrNull(values.examinationNotes),
    diagnosis: trimOrNull(values.diagnosis),
    advice: trimOrNull(values.advice),
    complete,
  });
}
