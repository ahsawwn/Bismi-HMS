import { z } from "zod";

import {
  idSchema,
  isoDateSchema,
  moneyPaiseSchema,
} from "@/shared/schemas/primitives";

export const STAFF_ROLES = [
  "doctor",
  "nurse",
  "receptionist",
  "technician",
  "admin",
  "cleaner",
  "other",
] as const;

const nullablePhone = z.string().max(20).nullable();
const nullableNotes = z.string().max(500).nullable();

export const staffSchema = z.object({
  id: idSchema,
  name: z.string().min(1).max(100),
  role: z.enum(STAFF_ROLES),
  phone: nullablePhone,
  monthlySalaryPaise: moneyPaiseSchema,
  joinedOn: isoDateSchema.nullable(),
  active: z.boolean(),
  notes: nullableNotes,
  createdAt: z.string(),
  /** Nurses only: the ward their phone login is scoped to. */
  assignedWardId: idSchema.nullable(),
});

export type Staff = z.infer<typeof staffSchema>;

export const createStaffSchema = staffSchema.omit({ id: true, createdAt: true, active: true });

export type CreateStaffInput = z.infer<typeof createStaffSchema>;

export const updateStaffSchema = staffSchema.omit({ id: true, createdAt: true });

export type UpdateStaffInput = z.infer<typeof updateStaffSchema>;
