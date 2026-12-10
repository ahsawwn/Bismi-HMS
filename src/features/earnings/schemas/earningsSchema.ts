import { z } from "zod";

import { idSchema, moneyPaiseSchema, signedMoneyPaiseSchema } from "@/shared/schemas/primitives";

const percentSchema = z.number().min(0).max(100);

export const compensationSchema = z.object({
  subjectType: z.enum(["doctor", "staff"]),
  subjectId: idSchema,
  name: z.string(),
  role: z.string(),
  baseSalaryPaise: moneyPaiseSchema,
  shareEnabled: z.boolean(),
  consultationSharePercent: percentSchema,
  labSharePercent: percentSchema,
  homeVisitSharePercent: percentSchema,
  homeVisitEnabled: z.boolean(),
  effectiveFrom: z.string().nullable(),
});
export type Compensation = z.infer<typeof compensationSchema>;

const sharePercent = z.number({ error: "Enter a percent" }).min(0, "0–100%").max(100, "0–100%");

export const doctorCompensationInputSchema = z
  .object({
    baseSalaryPaise: moneyPaiseSchema,
    shareEnabled: z.boolean(),
    consultationSharePercent: sharePercent,
    labSharePercent: sharePercent,
    homeVisitSharePercent: sharePercent,
    homeVisitEnabled: z.boolean(),
  })
  .refine(
    (v) => !v.shareEnabled || v.consultationSharePercent + v.labSharePercent + v.homeVisitSharePercent > 0,
    { message: "Set at least one share above 0%", path: ["consultationSharePercent"] },
  );
export type DoctorCompensationInput = z.infer<typeof doctorCompensationInputSchema>;

export const staffCompensationInputSchema = z
  .object({ shareEnabled: z.boolean(), labSharePercent: sharePercent })
  .refine((v) => !v.shareEnabled || v.labSharePercent > 0, {
    message: "Set a lab share above 0%",
    path: ["labSharePercent"],
  });
export type StaffCompensationInput = z.infer<typeof staffCompensationInputSchema>;

/** Collected amounts may dip below zero on a day a reversal lands. */
export const earningsRowSchema = z.object({
  subjectType: z.enum(["doctor", "staff"]),
  subjectId: idSchema,
  name: z.string(),
  role: z.string(),
  date: z.string(),
  shareEnabled: z.boolean(),
  consultationPercent: z.number(),
  labPercent: z.number(),
  homeVisitPercent: z.number(),
  consultationBilledPaise: moneyPaiseSchema,
  consultationCollectedPaise: signedMoneyPaiseSchema,
  consultationSharePaise: moneyPaiseSchema,
  labBilledPaise: moneyPaiseSchema,
  labCollectedPaise: signedMoneyPaiseSchema,
  labSharePaise: moneyPaiseSchema,
  homeVisitBilledPaise: moneyPaiseSchema,
  homeVisitCollectedPaise: signedMoneyPaiseSchema,
  homeVisitSharePaise: moneyPaiseSchema,
  totalSharePaise: moneyPaiseSchema,
  baseSalaryMonthlyPaise: moneyPaiseSchema,
  revenueHidden: z.boolean(),
});
export type EarningsRow = z.infer<typeof earningsRowSchema>;

export const dayEarningsSchema = z.object({
  date: z.string(),
  rows: z.array(earningsRowSchema),
  totalSharePaise: moneyPaiseSchema,
});
export type DayEarnings = z.infer<typeof dayEarningsSchema>;

export const earningsVisitSchema = z.object({
  visitId: idSchema,
  patientName: z.string(),
  visitType: z.string(),
  doctorName: z.string().nullable(),
  consultationPaise: moneyPaiseSchema,
  labPaise: moneyPaiseSchema,
  homeVisitPaise: moneyPaiseSchema,
  sharePaise: moneyPaiseSchema,
});
export type EarningsVisit = z.infer<typeof earningsVisitSchema>;

/** Only lab techs and nurses take a share (backend SHARE_STAFF_ROLES). */
export const SHARE_STAFF_ROLES = ["technician", "nurse"] as const;
