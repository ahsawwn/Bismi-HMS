import { z } from "zod";

// Counts only — the owner board carries no money fields.
export const doctorTokensSchema = z.object({
  doctorId: z.number().int().positive(),
  doctorName: z.string(),
  waiting: z.number().int().nonnegative(),
  inConsult: z.number().int().nonnegative(),
  done: z.number().int().nonnegative(),
});

export const ownerOpsSchema = z.object({
  businessDate: z.string(),
  shift: z
    .object({ shiftType: z.string(), openedAt: z.string(), openedBy: z.string().nullable() })
    .nullable(),
  doctors: z.array(doctorTokensSchema),
  labPending: z.number().int().nonnegative(),
  printPending: z.number().int().nonnegative(),
  ivRunning: z.number().int().nonnegative(),
});

export type DoctorTokens = z.infer<typeof doctorTokensSchema>;
export type OwnerOps = z.infer<typeof ownerOpsSchema>;
