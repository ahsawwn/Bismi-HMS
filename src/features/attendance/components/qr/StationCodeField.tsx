import type { UseFormRegisterReturn } from "react-hook-form";

import { FormMessage } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";

/**
 * The 6-digit code shown under the QR on the attendance station. Typing it
 * proves the same as scanning: you are at reception now.
 */
export function StationCodeField({
  id, registration, error,
}: { id: string; registration: UseFormRegisterReturn; error?: string }) {
  return (
    <div className="flex flex-col gap-1.5">
      <Label htmlFor={id}>Code from the reception screen</Label>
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
      {error && <FormMessage>{error}</FormMessage>}
      <p className="text-xs text-muted-foreground">
        Shown under the attendance QR at reception. It changes every minute and works once, or
        scan the QR with the Bismi app instead.
      </p>
    </div>
  );
}
