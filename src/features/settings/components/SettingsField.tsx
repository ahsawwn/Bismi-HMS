import type { ReactNode } from "react";

import { Label } from "@/shared/components/ui/label";
import { FormMessage } from "@/shared/components/ui/form";

export function SettingsField({
  id,
  label,
  error,
  hint,
  children,
}: {
  id: string;
  label: string;
  error?: string;
  hint?: string;
  children: ReactNode;
}) {
  return (
    <div className="space-y-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
      {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
      {error && (
        <FormMessage>
          {error}
        </FormMessage>
      )}
    </div>
  );
}
