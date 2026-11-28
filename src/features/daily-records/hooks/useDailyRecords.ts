import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  finalizeDailyRecord,
  getDailyRecord,
  listDailyRecords,
  reopenDailyRecord,
  updateDailyRecordNotes,
} from "../api/dailyRecordApi";
import type {
  FinalizeDailyRecordInput,
  ReopenDailyRecordInput,
} from "../schemas/dailyRecordSchema";
import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";

export const dailyRecordKeys = {
  all: ["daily-records"] as const,
  list: () => [...dailyRecordKeys.all, "list"] as const,
  detail: (date: string) => [...dailyRecordKeys.all, "detail", date] as const,
};

export function useDailyRecords() {
  return useQuery({ queryKey: dailyRecordKeys.list(), queryFn: listDailyRecords });
}

export function useDailyRecord(date: string) {
  return useQuery({
    queryKey: dailyRecordKeys.detail(date),
    queryFn: () => getDailyRecord(date),
    enabled: Boolean(date),
  });
}

function useDayMutation<TArgs>(mutationFn: (args: TArgs) => Promise<unknown>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn,
    onSuccess: () => invalidateFinancialViews(queryClient),
  });
}

export function useFinalizeDailyRecord() {
  return useDayMutation((args: { date: string; input: FinalizeDailyRecordInput }) =>
    finalizeDailyRecord(args.date, args.input)
  );
}

export function useReopenDailyRecord() {
  return useDayMutation((args: { date: string; input: ReopenDailyRecordInput }) =>
    reopenDailyRecord(args.date, args.input)
  );
}

export function useUpdateDailyRecordNotes() {
  return useDayMutation((args: { date: string; notes: string | null }) =>
    updateDailyRecordNotes(args.date, args.notes)
  );
}
