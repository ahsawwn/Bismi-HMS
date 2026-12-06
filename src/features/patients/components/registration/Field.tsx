import type { ReactNode } from "react";

import { FormLabel, FormMessage } from "@/shared/components/ui/form";
import { cn } from "@/shared/lib/utils";

/** Label above, error below. */
export function Field({
  label,
  htmlFor,
  required = false,
  error,
  className,
  children,
}: {
  label: string;
  htmlFor?: string;
  required?: boolean;
  error?: string;
  className?: string;
  children: ReactNode;
}) {
  return (
    <div className={cn("flex min-w-0 flex-col gap-1.5", className)}>
      <FormLabel htmlFor={htmlFor} required={required}>
        {label}
      </FormLabel>
      {children}
      <FormMessage className="mt-0" message={error} />
    </div>
  );
}
