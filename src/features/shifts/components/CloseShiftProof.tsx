import { useState } from "react";
import type { UseFormRegister, FieldErrors } from "react-hook-form";

import { OtpField } from "@/features/attendance/components/OtpField";
import { RequestOverrideDialog } from "@/features/attendance/components/qr/RequestOverrideDialog";
import { StationCodeField } from "@/features/attendance/components/qr/StationCodeField";
import { Button } from "@/shared/components/ui/button";
import type { CloseProof, CloseShiftFormValues } from "../schemas/shiftSchema";

interface CloseShiftProofProps {
  proof: CloseProof;
  /** The OTP fallback is on, so the closer may switch to a reception OTP. */
  otpFallback: boolean;
  onProofChange: (proof: CloseProof) => void;
  register: UseFormRegister<CloseShiftFormValues>;
  errors: FieldErrors<CloseShiftFormValues>;
  /** Counted cash in paise, for an override request (null until typed). */
  countedPaise: number | null;
  onOverrideSent: () => void;
}

/**
 * The close's proof of presence: the attendance station's code (scanning the
 * QR on the phone and choosing "Close shift" works too), a reception OTP while
 * that fallback is on, or a request for an admin override.
 */
export function CloseShiftProof({
  proof, otpFallback, onProofChange, register, errors, countedPaise, onOverrideSent,
}: CloseShiftProofProps) {
  const [asking, setAsking] = useState(false);
  if (proof === null) return null;
  return (
    <div className="flex flex-col gap-2">
      {proof === "qr" ? (
        <StationCodeField id="close-qr" registration={register("qrCode")} error={errors.qrCode?.message} />
      ) : (
        <OtpField id="close-otp" registration={register("otpCode")} error={errors.otpCode?.message} />
      )}
      <div className="flex flex-wrap gap-x-4">
        {otpFallback && (
          <Button
            type="button"
            variant="link"
            className="px-0"
            onClick={() => onProofChange(proof === "qr" ? "otp" : "qr")}
          >
            {proof === "qr" ? "Use a code from reception instead" : "Use the attendance screen code"}
          </Button>
        )}
        <Button
          type="button"
          variant="link"
          className="px-0"
          disabled={countedPaise === null}
          title={countedPaise === null ? "Enter the cash counted first" : undefined}
          onClick={() => setAsking(true)}
        >
          Request admin override
        </Button>
      </div>
      <RequestOverrideDialog
        open={asking}
        onOpenChange={setAsking}
        action="shift_close"
        closingCashPaise={countedPaise}
        onSent={onOverrideSent}
      />
    </div>
  );
}
