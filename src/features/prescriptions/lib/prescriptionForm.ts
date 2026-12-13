import type { Consultation } from "@/features/consultations/schemas/consultationSchema";
import type {
  CreatePrescriptionInput,
  Prescription,
  UpdatePrescriptionInput,
} from "../schemas/prescriptionSchema";

export const emptyItem: CreatePrescriptionInput["items"][number] = {
  medicineName: "",
  dosage: null,
  frequency: null,
  durationDays: null,
  instructions: null,
  drugId: null,
};

export const emptyToNull = (value: unknown) =>
  value === "" || value === null || value === undefined ? null : String(value);
export const numberOrNull = (value: unknown) =>
  value === "" || value === null || value === undefined ? null : Number(value);
const trimOrNull = (value: string | null | undefined) => value?.trim() || null;

export function prescriptionDefaults(
  visitId: number,
  doctorId: number | null,
  prescription?: Prescription,
): CreatePrescriptionInput {
  if (!prescription) {
    return {
      visitId,
      doctorId,
      complaints: null,
      diagnosis: null,
      advice: null,
      followUpOn: null,
      items: [{ ...emptyItem }],
    };
  }
  return {
    visitId: prescription.visitId,
    doctorId: prescription.doctorId ?? doctorId,
    complaints: prescription.complaints,
    diagnosis: prescription.diagnosis,
    advice: prescription.advice,
    followUpOn: prescription.followUpOn,
    items: prescription.items.map((item) => ({
      medicineName: item.medicineName,
      dosage: item.dosage,
      frequency: item.frequency,
      durationDays: item.durationDays,
      instructions: item.instructions,
      drugId: item.drugId ?? null,
    })),
  };
}

/**
 * Builds the API input. When the visit has a consultation, its complaints,
 * diagnosis, advice and follow-up are the source of truth — the doctor already
 * typed them there and is never asked again.
 */
export function toPrescriptionInput(
  values: CreatePrescriptionInput,
  consultation: Consultation | null | undefined,
): UpdatePrescriptionInput {
  const notes = consultation
    ? {
        complaints: consultation.chiefComplaints,
        diagnosis: consultation.diagnosis,
        advice: consultation.advice,
        followUpOn: consultation.followUpOn,
      }
    : values;
  return {
    doctorId: values.doctorId,
    complaints: trimOrNull(notes.complaints),
    diagnosis: trimOrNull(notes.diagnosis),
    advice: trimOrNull(notes.advice),
    followUpOn: notes.followUpOn || null,
    items: values.items.map((item) => ({
      medicineName: item.medicineName.trim(),
      dosage: trimOrNull(item.dosage),
      frequency: trimOrNull(item.frequency),
      durationDays: item.durationDays,
      instructions: trimOrNull(item.instructions),
      drugId: item.drugId ?? null,
    })),
  };
}
