import type { UseFormRegisterReturn } from "react-hook-form";

import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { FormMessage } from "@/shared/components/ui/form";

interface OtpFieldProps {
  id: string;
  registration: UseFormRegisterReturn;
  error?: string;
}

/** The 6-digit reception code, shared by check-out and shift close. */
export function OtpField({ id, registration, error }: OtpFieldProps) {
  return (
    <div className="flex flex-col gap-1.5">
      <Label htmlFor={id}>Code from reception</Label>
      <Input
        id={id}
        inputMode="numeric"
        autoComplete="one-time-code"
        pattern="\d{6}"
        maxLength={6}
        placeholder="6-digit code"
        className="tabular h-11 font-mono text-lg tracking-[0.3em]"
        {...registration}
      />
      {error && (
        <FormMessage>
          {error}
        </FormMessage>
      )}
      <p className="text-xs text-muted-foreground">
        Ask reception to generate one on the Attendance page. It expires in 5 minutes.
      </p>
    </div>
  );
}
