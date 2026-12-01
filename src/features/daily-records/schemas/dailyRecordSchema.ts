import { z } from "zod";

import {
  businessDateSchema,
  idSchema,
  moneyPaiseSchema,
  signedMoneyPaiseSchema,
} from "@/shared/schemas/primitives";
import { expenseSchema } from "@/features/expenses/schemas/expenseSchema";
import { shiftCodeSchema } from "@/features/shifts/schemas/shiftSchema";
import { methodTotalsSchema } from "@/features/payments/schemas/paymentSchema";
import { incomeSchema } from "@/features/income/schemas/incomeSchema";
import { salaryPaymentSchema } from "@/features/payroll/schemas/payrollSchema";

export const dailyRecordSchema = z.object({
  id: idSchema,
  businessDate: businessDateSchema,
  openingBalancePaise: signedMoneyPaiseSchema,
  // Refunds can outweigh the day's receipts.
  totalIncomePaise: signedMoneyPaiseSchema,
  totalExpensePaise: moneyPaiseSchema,
  totalPayrollPaise: moneyPaiseSchema,
  closingBalancePaise: signedMoneyPaiseSchema,
  status: z.enum(["draft", "finalized"]),
  finalizedAt: z.string().nullable(),
  finalizedBy: z.string().nullable(),
  reopenedAt: z.string().nullable(),
  reopenedReason: z.string().nullable(),
  notes: z.string().nullable(),
  createdAt: z.string(),
});

export type DailyRecord = z.infer<typeof dailyRecordSchema>;

export const dailyShiftSchema = z.object({
  id: idSchema,
  shiftType: shiftCodeSchema,
  openedBy: z.string().nullable(),
  openingCashPaise: moneyPaiseSchema,
  closed: z.boolean(),
});

export type DailyShift = z.infer<typeof dailyShiftSchema>;

export const dailyRecordDetailSchema = z.object({
  record: dailyRecordSchema,
  shifts: z.array(dailyShiftSchema),
  openShiftIds: z.array(idSchema),
  chargeIncomePaise: signedMoneyPaiseSchema,
  receiptsByMethod: methodTotalsSchema,
  miscIncomePaise: moneyPaiseSchema,
  miscIncome: z.array(incomeSchema),
  expenses: z.array(expenseSchema),
  payroll: z.array(salaryPaymentSchema),
  suggestedFinalizedBy: z.string().nullable(),
});

export type DailyRecordDetail = z.infer<typeof dailyRecordDetailSchema>;

export const finalizeDailyRecordSchema = z.object({
  finalizedBy: z.string().min(1, "Enter who finalized the day").max(100),
  notes: z.string().max(500).nullable(),
});

export type FinalizeDailyRecordInput = z.infer<typeof finalizeDailyRecordSchema>;

export const reopenDailyRecordSchema = z.object({
  reason: z.string().min(1, "A reason is required").max(300),
});

export type ReopenDailyRecordInput = z.infer<typeof reopenDailyRecordSchema>;
