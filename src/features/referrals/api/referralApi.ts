import { z } from "zod";

import { apiCall } from "@/shared/lib/api";

export const referralShareSchema = z.object({
  enabled: z.boolean(),
  reason: z.string().nullable(),
  idcName: z.string(),
  url: z.string().nullable(),
  message: z.string(),
});
export type ReferralShare = z.infer<typeof referralShareSchema>;

export const whatsappSettingsSchema = z.object({
  enabled: z.boolean(),
  idcNumber: z.string(),
  idcName: z.string(),
});
export type WhatsappSettings = z.infer<typeof whatsappSettingsSchema>;

export function getReferralShare(labOrderId: number): Promise<ReferralShare> {
  return apiCall("GET", "/get_referral_share", { labOrderId }, referralShareSchema);
}

export function markReferralShared(labOrderId: number): Promise<boolean> {
  return apiCall("POST", "/mark_referral_shared", { labOrderId }, z.boolean());
}

export function getWhatsappSettings(): Promise<WhatsappSettings> {
  return apiCall("GET", "/get_whatsapp_settings", undefined, whatsappSettingsSchema);
}

export function saveWhatsappSettings(input: WhatsappSettings): Promise<WhatsappSettings> {
  return apiCall("POST", "/save_whatsapp_settings", { input }, whatsappSettingsSchema);
}
