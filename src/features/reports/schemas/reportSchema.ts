import { z } from "zod";

import { isoDateSchema } from "@/shared/schemas/primitives";

export const reportPathSchema = z.string().min(1);

export const monthSchema = z
  .string()
  .regex(/^\d{4}-\d{2}$/, "Expected YYYY-MM")
  .refine((value) => {
    const month = Number(value.slice(5));
    return month >= 1 && month <= 12;
  }, "Invalid month");

export const dateRangeSchema = z
  .object({
    startDate: isoDateSchema,
    endDate: isoDateSchema,
  })
  .refine((value) => value.startDate <= value.endDate, {
    message: "Start date must be on or before end date",
    path: ["endDate"],
  });

export type DateRangeInput = z.infer<typeof dateRangeSchema>;
export type ReportPath = z.infer<typeof reportPathSchema>;
