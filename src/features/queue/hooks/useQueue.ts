import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { callNextToken, getQueueDisplay, issueToken, listQueue, setTokenStatus } from "../api/queueApi";
import type { QueueFilter } from "../schemas/queueSchema";

export const queueKeys = {
  all: ["queue"] as const,
  list: (filter: QueueFilter) =>
    [...queueKeys.all, "list", filter.businessDate, filter.doctorId ?? "all"] as const,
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
  return () => queryClient.invalidateQueries({ queryKey: queueKeys.all });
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
