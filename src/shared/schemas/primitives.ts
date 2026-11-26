import { z } from "zod";

export const idSchema = z.number().int().positive();

export const moneyPaiseSchema = z.number().int().nonnegative();

export const quantitySchema = z.number().int().nonnegative();

/** Soft phone validation: empty is allowed, as are +, digits, dashes and spaces. */
export const phoneSchema = z
  .string()
  .max(20)
  .regex(/^[+0-9 -]*$/, "Use digits, spaces, dashes or a leading +");

/** Balances may go negative when expenses outpace cash on hand. */
export const signedMoneyPaiseSchema = z.number().int();

export const isoDateSchema = z
  .string()
  .regex(/^\d{4}-\d{2}-\d{2}$/, "Expected date in YYYY-MM-DD format")
  .refine((value) => {
    const year = Number(value.slice(0, 4));
    const month = Number(value.slice(5, 7));
    const day = Number(value.slice(8, 10));
    const date = new Date(0);
    date.setUTCFullYear(year, month - 1, day);
    return (
      date.getUTCFullYear() === year &&
      date.getUTCMonth() === month - 1 &&
      date.getUTCDate() === day
    );
  }, "Invalid calendar date");

/** Alias used by day-book records to make their intent explicit. */
export const businessDateSchema = isoDateSchema;

export const monthSchema = z
  .string()
  .regex(/^\d{4}-\d{2}$/, "Expected month in YYYY-MM format")
  .refine((value) => {
    const month = Number(value.slice(5));
    return month >= 1 && month <= 12;
  }, "Invalid month");
