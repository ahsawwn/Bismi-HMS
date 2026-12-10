import { MessageCircle } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/shared/components/ui/tooltip";
import { useReferralShare, useShareReferral } from "../hooks/useReferrals";

/**
 * "Share with IDC": opens WhatsApp (app, or web.whatsapp.com) with the referral
 * text filled in. Nothing is sent until the user taps Send there. Disabled with
 * the reason while WhatsApp is off or no IDC number is set.
 */
export function ShareReferralButton({ labOrderId, size = "sm" }: { labOrderId: number; size?: "sm" | "default" }) {
  const share = useReferralShare(labOrderId);
  const open = useShareReferral();
  const data = share.data;
  const button = (
    <Button
      type="button"
      size={size}
      variant="outline"
      loading={open.isPending}
      disabled={!data?.enabled || !data.url}
      onClick={(event) => {
        event.stopPropagation();
        if (data?.url) open.mutate({ labOrderId, url: data.url });
      }}
    >
      <MessageCircle /> Share with IDC
    </Button>
  );
  const tip = share.isError ? share.error.message : data?.enabled ? `Opens WhatsApp to ${data.idcName}` : data?.reason;
  if (!tip) return button;
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <span tabIndex={0} className="inline-flex">{button}</span>
      </TooltipTrigger>
      <TooltipContent>{tip}</TooltipContent>
    </Tooltip>
  );
}
