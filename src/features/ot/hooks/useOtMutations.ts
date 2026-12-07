import { useMutation, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { bloodKeys } from "@/features/bloodbank/hooks/useBloodBank";
import * as api from "../api/otApi";
import type { RoomForm } from "../schemas/otForms";
import type { SurgeryDetail } from "../schemas/otSchema";
import { otKeys } from "./useOt";

/** Every surgery mutation returns the fresh detail; warnings surface as toasts. */
/** `success: null` leaves both toasts to the caller (e.g. ReasonDialog shows its own). */
export function useSurgeryMutation<Args>(run: (args: Args) => Promise<SurgeryDetail>, success?: string | null) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: (detail) => {
      queryClient.setQueryData(otKeys.surgery(detail.surgery.id), detail);
      void queryClient.invalidateQueries({ queryKey: otKeys.all });
      void queryClient.invalidateQueries({ queryKey: bloodKeys.all });
      void queryClient.invalidateQueries({ queryKey: ["visits"] });
      if (success) toast.success(success);
      for (const warning of detail.warnings) toast.warning(warning);
    },
    onError: (error) => {
      if (success !== null) toast.error(error.message);
    },
  });
}

export function useSaveRoom() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, input, active }: { id: number | null; input: RoomForm; active: boolean }) =>
      id === null ? api.createOtRoom(input) : api.updateOtRoom(id, input, active),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: otKeys.all }),
  });
}

export const useStartSurgery = () => useSurgeryMutation((id: number) => api.startSurgery(id), "Surgery started");
export const useSignSurgery = () =>
  useSurgeryMutation((id: number) => api.signSurgery(id), "Operative notes signed and locked");
export const useReschedule = () =>
  useSurgeryMutation(
    (args: { id: number; date: string; start: string; roomId: number }) =>
      api.rescheduleSurgery(args.id, args.date, args.start, args.roomId),
    "Surgery moved",
  );
