import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import {
  approvePrintRequest,
  listPendingPrintRequests,
  markPrinted,
  pollPrintRequest,
  rejectPrintRequest,
  requestPrint,
} from "../api/printRequestApi";
import type { RejectPrintRequestInput } from "../schemas/printRequestSchema";

export const printRequestKeys = {
  all: ["print-requests"] as const,
  pending: () => [...printRequestKeys.all, "pending"] as const,
  detail: (id: number) => [...printRequestKeys.all, "detail", id] as const,
};

export function useRequestPrint() {
  return useMutation({ mutationFn: requestPrint, onError: (error) => toast.error(error.message) });
}

/** Polls every 3s while the lab has not decided yet. */
export function usePollPrintRequest(id: number | null) {
  return useQuery({
    queryKey: printRequestKeys.detail(id ?? 0),
    queryFn: () => pollPrintRequest(id as number),
    enabled: id !== null,
    refetchInterval: (query) => (query.state.data?.status === "pending" ? 3_000 : false),
  });
}

export function useMarkPrinted() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: markPrinted,
    onSuccess: (data) => queryClient.setQueryData(printRequestKeys.detail(data.id), data),
    onError: (error) => toast.error(error.message),
  });
}

export function usePendingPrintRequests(intervalMs = 5_000) {
  return useQuery({
    queryKey: printRequestKeys.pending(),
    queryFn: listPendingPrintRequests,
    refetchInterval: intervalMs,
  });
}

export function useApprovePrintRequest() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: approvePrintRequest,
    onSuccess: (data) => {
      toast.success(`Approved print for ${data.patientName}`);
      return queryClient.invalidateQueries({ queryKey: printRequestKeys.all });
    },
    onError: (error) => toast.error(error.message),
  });
}

export function useRejectPrintRequest() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: RejectPrintRequestInput }) => rejectPrintRequest(id, input),
    onSuccess: (data) => {
      toast.success(`Rejected print for ${data.patientName}`);
      return queryClient.invalidateQueries({ queryKey: printRequestKeys.all });
    },
    onError: (error) => toast.error(error.message),
  });
}
