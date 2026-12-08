import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import {
  approvePrintRequest,
  isDesktopPrintAvailable,
  listPendingPrintRequests,
  listPrintInbox,
  listReadyPrescriptions,
  markPrinted,
  openPrintRequest,
  pollPrintRequest,
  printPrintRequest,
  rejectPrintRequest,
  requestPrint,
  savePrintRequest,
} from "../api/printRequestApi";
import { NOTIFICATIONS_QUERY_KEY } from "@/shared/hooks/useNotificationStream";
import type { PrintRequest, RejectPrintRequestInput } from "../schemas/printRequestSchema";

export const printRequestKeys = {
  all: ["print-requests"] as const,
  pending: () => [...printRequestKeys.all, "pending"] as const,
  inbox: () => [...printRequestKeys.all, "inbox"] as const,
  readyPrescriptions: () => [...printRequestKeys.all, "ready-prescriptions"] as const,
  detail: (id: number) => [...printRequestKeys.all, "detail", id] as const,
  desktopPrint: () => [...printRequestKeys.all, "desktop-print"] as const,
};

export function useRequestPrint() {
  return useMutation({ mutationFn: requestPrint, onError: (error) => toast.error(error.message) });
}

/** Refreshes every print list, and the badge that a print clears on the server. */
function useRefreshAfterPrint() {
  const queryClient = useQueryClient();
  return () => {
    void queryClient.invalidateQueries({ queryKey: printRequestKeys.all });
    void queryClient.invalidateQueries({ queryKey: NOTIFICATIONS_QUERY_KEY });
  };
}

/** Reception's release queue: auto-approved jobs plus lab-approved reports. */
export function usePrintInbox(intervalMs = 10_000) {
  return useQuery({
    queryKey: printRequestKeys.inbox(),
    queryFn: listPrintInbox,
    refetchInterval: intervalMs,
  });
}

/** Prescriptions reception can print without the doctor pressing "Send Rx". */
export function useReadyPrescriptions(intervalMs = 10_000) {
  return useQuery({
    queryKey: printRequestKeys.readyPrescriptions(),
    queryFn: listReadyPrescriptions,
    refetchInterval: intervalMs,
  });
}

/** Opens the document, then records the print so the inbox shows it as done. */
export function useOpenPrintRequest() {
  const refresh = useRefreshAfterPrint();
  return useMutation({
    mutationFn: async (request: PrintRequest) => {
      await openPrintRequest(request);
      if (request.status === "approved") {
        await markPrinted(request.id);
      }
      return request;
    },
    onSuccess: refresh,
    onError: (error) => toast.error(error.message),
  });
}

/** True only for the local desktop; phones must not spool on the host. */
export function useDesktopPrintAvailable() {
  return useQuery({
    queryKey: printRequestKeys.desktopPrint(),
    queryFn: isDesktopPrintAvailable,
    staleTime: Number.POSITIVE_INFINITY,
  });
}

/** Save to the user's machine (or download on LAN); does not change job status. */
export function useSavePrintRequest() {
  return useMutation({
    mutationFn: savePrintRequest,
    onError: (error) => toast.error(error.message),
  });
}

/** Spools on the desktop and marks the job printed only after success. */
export function useDirectPrintRequest() {
  const refresh = useRefreshAfterPrint();
  return useMutation({
    mutationFn: printPrintRequest,
    onSuccess: refresh,
    onError: (error) => toast.error(error.message),
  });
}

/** The decision is pushed over SSE; the 3s poll covers a dropped stream. */
export function usePollPrintRequest(id: number | null) {
  return useQuery({
    queryKey: printRequestKeys.detail(id ?? 0),
    queryFn: () => pollPrintRequest(id as number),
    enabled: id !== null,
    refetchInterval: (query) => (query.state.data?.status === "pending" ? 3_000 : false),
  });
}

export function useMarkPrinted() {
  const refresh = useRefreshAfterPrint();
  return useMutation({
    mutationFn: markPrinted,
    onSuccess: refresh,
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
