import { z } from "zod";

import { idSchema, isoDateSchema } from "@/shared/schemas/primitives";

export const SHIFT_TYPES = ["morning", "evening", "night", "off"] as const;
export type ShiftType = (typeof SHIFT_TYPES)[number];

export const rosterEntrySchema = z.object({
  id: idSchema,
  staffId: idSchema,
  staffName: z.string(),
  rosterDate: isoDateSchema,
  shiftType: z.enum(SHIFT_TYPES),
  startTime: z.string().nullable(),
  endTime: z.string().nullable(),
  notes: z.string().nullable(),
  createdBy: z.number().int().nullable(),
  createdAt: z.string(),
  reminderSentAt: z.string().nullable(),
});
export type RosterEntry = z.infer<typeof rosterEntrySchema>;

export const staffRosterSchema = z.object({
  staffId: idSchema,
  staffName: z.string(),
  staffRole: z.string(),
  hasAccount: z.boolean(),
  entries: z.array(rosterEntrySchema),
});
export type StaffRoster = z.infer<typeof staffRosterSchema>;

export const bulkResultSchema = z.object({
  entries: z.number().int().nonnegative(),
  notifications: z.number().int().nonnegative(),
});

const time = z.string().regex(/^\d{2}:\d{2}$/, "Use HH:MM");

/** Shift fields shared by the cell editor and bulk assign. */
export const shiftFieldsSchema = z
  .object({
    shiftType: z.enum(SHIFT_TYPES),
    startTime: time.nullable(),
    endTime: time.nullable(),
    notes: z.string().max(300).nullable(),
  })
  .refine((v) => v.shiftType === "off" || (v.startTime && v.endTime), {
    message: "Start and end times are required for a shift",
    path: ["startTime"],
  });
export type ShiftFields = z.infer<typeof shiftFieldsSchema>;

export type SaveRosterInput = ShiftFields & { staffId: number; rosterDate: string };

export const bulkAssignSchema = z
  .object({
    staffIds: z.array(idSchema).min(1, "Choose at least one staff member"),
    fromDate: isoDateSchema,
    toDate: isoDateSchema,
    shiftType: z.enum(SHIFT_TYPES),
    startTime: time.nullable(),
    endTime: time.nullable(),
    notes: z.string().max(300).nullable(),
  })
  .refine((v) => v.toDate >= v.fromDate, { message: "End date is before start date", path: ["toDate"] })
  .refine((v) => v.shiftType === "off" || (v.startTime && v.endTime), {
    message: "Start and end times are required for a shift",
    path: ["startTime"],
  });
export type BulkAssignInput = z.infer<typeof bulkAssignSchema>;
