import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  callNextToken,
  cancelToken,
  getQueueDisplay,
  issueToken,
  listQueue,
  listQueueGroups,
  markTokenDone,
  recallToken,
  setTokenStatus,
  skipToken,
  unskipToken,
} from "../api/queueApi";
import type { CancelTokenInput, QueueFilter } from "../schemas/queueSchema";
import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";

export const queueKeys = {
  all: ["queue"] as const,
  list: (filter: QueueFilter) =>
    [...queueKeys.all, "list", filter.businessDate, filter.doctorId ?? "all"] as const,
  grouped: (businessDate: string) =>
    [...queueKeys.all, "grouped", businessDate] as const,
  display: (filter: QueueFilter) =>
    [...queueKeys.all, "display", filter.businessDate, filter.doctorId ?? "all"] as const,
};

export function useQueue(filter: QueueFilter, enabled = true) {
  return useQuery({
    queryKey: queueKeys.list(filter),
    queryFn: () => listQueue(filter),
    enabled,
    refetchInterval: enabled ? 5_000 : false,
  });
}

/** Live grouped board; one poll covers every doctor lane. */
export function useQueueGroups(businessDate: string) {
  return useQuery({
    queryKey: queueKeys.grouped(businessDate),
    queryFn: () => listQueueGroups(businessDate),
    refetchInterval: 5_000,
  });
}

/** Public screen: poll every five seconds, including while in the background. */
export function useQueueDisplay(filter: QueueFilter) {
  return useQuery({
    queryKey: queueKeys.display(filter),
    queryFn: () => getQueueDisplay(filter),
    refetchInterval: 5000,
    refetchIntervalInBackground: true,
  });
}

function useInvalidateQueue() {
  const queryClient = useQueryClient();
  return () => invalidateFinancialViews(queryClient);
}

export function useIssueToken() {
  const invalidate = useInvalidateQueue();
  return useMutation({ mutationFn: issueToken, onSuccess: invalidate });
}

export function useCallNextToken() {
  const invalidate = useInvalidateQueue();
  return useMutation({ mutationFn: callNextToken, onSuccess: invalidate });
}

export function useSetTokenStatus() {
  const invalidate = useInvalidateQueue();
  return useMutation({ mutationFn: setTokenStatus, onSuccess: invalidate });
}

export function useRecallToken() {
  const invalidate = useInvalidateQueue();
  return useMutation({ mutationFn: recallToken, onSuccess: invalidate });
}

export function useMarkTokenDone() {
  const invalidate = useInvalidateQueue();
  return useMutation({ mutationFn: markTokenDone, onSuccess: invalidate });
}

export function useSkipToken() {
  const invalidate = useInvalidateQueue();
  return useMutation({ mutationFn: skipToken, onSuccess: invalidate });
}

export function useUnskipToken() {
  const invalidate = useInvalidateQueue();
  return useMutation({ mutationFn: unskipToken, onSuccess: invalidate });
}

export function useCancelToken() {
  const invalidate = useInvalidateQueue();
  return useMutation({ mutationFn: cancelToken, onSuccess: invalidate });
}

export type { CancelTokenInput };
