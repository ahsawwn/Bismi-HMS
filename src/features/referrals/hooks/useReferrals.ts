import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { openExternal } from "@/shared/lib/openExternal";
import {
  getReferralShare,
  getWhatsappSettings,
  markReferralShared,
  saveWhatsappSettings,
  type WhatsappSettings,
} from "../api/referralApi";

export const referralKeys = {
  share: (labOrderId: number) => ["referrals", "share", labOrderId] as const,
  whatsapp: ["referrals", "whatsapp"] as const,
};

export function useReferralShare(labOrderId: number) {
  return useQuery({ queryKey: referralKeys.share(labOrderId), queryFn: () => getReferralShare(labOrderId) });
}

/** Opens WhatsApp with the referral text, then records `referral.shared`. */
export function useShareReferral() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async ({ labOrderId, url }: { labOrderId: number; url: string }) => {
      await openExternal(url);
      return markReferralShared(labOrderId);
    },
    onSuccess: (_, { labOrderId }) => {
      toast.success("WhatsApp opened with referral details. Tap Send in WhatsApp to deliver.");
      void queryClient.invalidateQueries({ queryKey: ["labs"] });
      void queryClient.invalidateQueries({ queryKey: referralKeys.share(labOrderId) });
    },
    onError: (error) => toast.error(error.message),
  });
}

export function useWhatsappSettings() {
  return useQuery({ queryKey: referralKeys.whatsapp, queryFn: getWhatsappSettings });
}

export function useSaveWhatsappSettings() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: WhatsappSettings) => saveWhatsappSettings(input),
    onSuccess: () => void queryClient.invalidateQueries({ queryKey: ["referrals"] }),
  });
}
