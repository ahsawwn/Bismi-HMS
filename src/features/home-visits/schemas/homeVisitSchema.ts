import { z } from "zod";

import { createPatientSchema } from "@/features/patients/schemas/patientSchema";
import { idSchema } from "@/shared/schemas/primitives";

/**
 * Reception's "Schedule Home Visit" dialog — a separate flow from the
 * `NewVisitDialog` "Home visit" toggle (which still requires a doctor).
 * Here doctor and nurse are each optional; at least one is required.
 */
export const homeVisitFormSchema = z
  .object({
    doctorId: idSchema.nullable(),
    nurseStaffId: idSchema.nullable(),
    address: z.string().min(1, "Address is required").max(500),
    scheduledDate: z.string().min(1, "Date is required"),
    scheduledTime: z.string().min(1, "Time is required"),
    chargePaise: z.number().int().min(0),
    notes: z.string().max(500).nullable(),
  })
  .refine((value) => value.doctorId !== null || value.nurseStaffId !== null, {
    message: "Assign at least one of doctor or nurse",
    path: ["nurseStaffId"],
  });
export type HomeVisitFormValues = z.infer<typeof homeVisitFormSchema>;

export const scheduleHomeVisitInputSchema = z.object({
  patientId: idSchema.nullable(),
  newPatient: createPatientSchema.nullable(),
  doctorId: idSchema.nullable(),
  nurseStaffId: idSchema.nullable(),
  address: z.string(),
  scheduledAt: z.string(),
  chargePaise: z.number().int(),
  notes: z.string().nullable(),
});
export type ScheduleHomeVisitInput = z.infer<typeof scheduleHomeVisitInputSchema>;

export const scheduleHomeVisitResultSchema = z.object({
  visitId: idSchema,
  patientName: z.string(),
  doctorTaskId: idSchema.nullable(),
  nurseTaskId: idSchema.nullable(),
});
export type ScheduleHomeVisitResult = z.infer<typeof scheduleHomeVisitResultSchema>;

export const homeVisitDetailSchema = z.object({
  visitId: idSchema,
  patientName: z.string(),
  status: z.string(),
  address: z.string().nullable(),
  scheduledAt: z.string().nullable(),
  startedAt: z.string().nullable(),
  endedAt: z.string().nullable(),
  durationMinutes: z.number().nullable(),
  notes: z.string().nullable(),
  doctorId: idSchema.nullable(),
  doctorName: z.string().nullable(),
  nurseStaffId: idSchema.nullable(),
  nurseName: z.string().nullable(),
});
export type HomeVisitDetail = z.infer<typeof homeVisitDetailSchema>;

export const homeVisitDefaultsSchema = z.object({
  defaultChargePaise: z.number().int(),
  defaultDurationMinutes: z.number().int(),
});
export type HomeVisitDefaults = z.infer<typeof homeVisitDefaultsSchema>;
