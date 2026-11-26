import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  dailyRecordDetailSchema,
  dailyRecordSchema,
  type FinalizeDailyRecordInput,
  type ReopenDailyRecordInput,
} from "../schemas/dailyRecordSchema";

export async function listDailyRecords() {
  const result = await invokeCommand<unknown>("list_daily_records");
  if (!result.ok) throw new Error(result.error.message);
  return z.array(dailyRecordSchema).parse(result.data);
}

export async function getDailyRecord(date: string) {
  const result = await invokeCommand<unknown>("get_daily_record", { date });
  if (!result.ok) throw new Error(result.error.message);
  return dailyRecordDetailSchema.parse(result.data);
}

export async function finalizeDailyRecord(date: string, input: FinalizeDailyRecordInput) {
  const result = await invokeCommand<unknown>("finalize_daily_record", { date, input });
  if (!result.ok) throw new Error(result.error.message);
  return dailyRecordSchema.parse(result.data);
}

export async function reopenDailyRecord(date: string, input: ReopenDailyRecordInput) {
  const result = await invokeCommand<unknown>("reopen_daily_record", { date, input });
  if (!result.ok) throw new Error(result.error.message);
  return dailyRecordSchema.parse(result.data);
}

export async function updateDailyRecordNotes(date: string, notes: string | null) {
  const result = await invokeCommand<unknown>("update_daily_record_notes", { date, notes });
  if (!result.ok) throw new Error(result.error.message);
  return dailyRecordSchema.parse(result.data);
}
