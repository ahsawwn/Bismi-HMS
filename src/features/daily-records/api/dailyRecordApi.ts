import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  dailyRecordDetailSchema,
  dailyRecordSchema,
  type FinalizeDailyRecordInput,
  type ReopenDailyRecordInput,
} from "../schemas/dailyRecordSchema";

export function listDailyRecords() {
  return apiCall("GET", "/list_daily_records", undefined, z.array(dailyRecordSchema));
}

export function getDailyRecord(date: string) {
  return apiCall("GET", "/get_daily_record", { date }, dailyRecordDetailSchema);
}

export function finalizeDailyRecord(date: string, input: FinalizeDailyRecordInput) {
  return apiCall("POST", "/finalize_daily_record", { date, input }, dailyRecordSchema);
}

export function reopenDailyRecord(date: string, input: ReopenDailyRecordInput) {
  return apiCall("POST", "/reopen_daily_record", { date, input }, dailyRecordSchema);
}

export function updateDailyRecordNotes(date: string, notes: string | null) {
  return apiCall("POST", "/update_daily_record_notes", { date, notes }, dailyRecordSchema);
}
