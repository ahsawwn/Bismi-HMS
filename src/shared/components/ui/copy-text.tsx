import type { KeyboardEvent, MouseEvent } from "react";
import { toast } from "sonner";

import { copyText } from "@/shared/lib/clipboard";
import { cn } from "@/shared/lib/utils";

/** Text that copies itself when clicked; safe inside clickable table rows. */
export function CopyText({
  value,
  label,
  className,
}: {
  value: string;
  label: string;
  className?: string;
}) {
  async function onClick(event: MouseEvent) {
    event.stopPropagation();
    if (await copyText(value)) toast.success(`${label} copied`);
    else toast.error(`Could not copy the ${label}. Select and copy it instead.`);
  }

  return (
    <button
      type="button"
      title={`Copy ${label}`}
      aria-label={`Copy ${label} ${value}`}
      onClick={(event) => void onClick(event)}
      onKeyDown={(event: KeyboardEvent) => event.stopPropagation()}
      className={cn(
        "tabular cursor-copy rounded-sm text-left select-text hover:underline focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none",
        className,
      )}
    >
      {value}
    </button>
  );
}

/** Small gray CNIC for rows that show a patient name; nothing without one. */
export function PatientCnic({ cnic }: { cnic: string | null | undefined }) {
  if (!cnic) return null;
  return <CopyText value={cnic} label="CNIC" className="text-xs text-muted-foreground" />;
}
