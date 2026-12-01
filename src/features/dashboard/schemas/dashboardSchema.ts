import { z } from "zod";

import { idSchema, isoDateSchema, moneyPaiseSchema, signedMoneyPaiseSchema } from "@/shared/schemas/primitives";
import { shiftSchema } from "@/features/shifts/schemas/shiftSchema";
import { visitSchema } from "@/features/visits/schemas/visitSchema";

export const todaySummarySchema = z.object({
  visits: z.number().int().nonnegative(),
  completedVisits: z.number().int().nonnegative(),
  revenuePaise: moneyPaiseSchema,
  cashPaise: signedMoneyPaiseSchema,
  miscIncomePaise: moneyPaiseSchema,
  expensesPaise: moneyPaiseSchema,
  payrollPaise: moneyPaiseSchema,
  netPaise: z.number().int(),
});

export const dayBookCardSchema = z.object({
  businessDate: isoDateSchema,
  status: z.enum(["none", "draft", "finalized"]),
  closingBalancePaise: signedMoneyPaiseSchema.nullable(),
  openShiftIds: z.array(idSchema),
});

export const dayPointSchema = z.object({
  date: isoDateSchema,
  revenuePaise: moneyPaiseSchema,
  visits: z.number().int().nonnegative(),
});

export const categoryPointSchema = z.object({
  category: z.string(),
  amountPaise: moneyPaiseSchema,
});

export const doctorPointSchema = z.object({
  doctorName: z.string(),
  visits: z.number().int().nonnegative(),
  revenuePaise: moneyPaiseSchema,
});

export const dashboardSummarySchema = z.object({
  activeShift: shiftSchema.nullable(),
  today: todaySummarySchema,
  dayBook: dayBookCardSchema,
  last7Days: z.array(dayPointSchema),
  categorySplitToday: z.array(categoryPointSchema),
  topDoctorsThisWeek: z.array(doctorPointSchema),
  recentVisits: z.array(visitSchema),
  alerts: z.array(z.string()),
});

export type TodaySummary = z.infer<typeof todaySummarySchema>;
export type DayBookCard = z.infer<typeof dayBookCardSchema>;
export type DayPoint = z.infer<typeof dayPointSchema>;
export type CategoryPoint = z.infer<typeof categoryPointSchema>;
export type DoctorPoint = z.infer<typeof doctorPointSchema>;
export type DashboardSummary = z.infer<typeof dashboardSummarySchema>;
