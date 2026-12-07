import type { Control } from "react-hook-form";
import { ChevronDown } from "lucide-react";

import { cn } from "@/shared/lib/utils";
import type { UpdateLabTestInput } from "../../schemas/labSchema";
import { RangesEditor } from "./RangesEditor";

/** Collapsible range editor under the test form. */
export function RangesSection({
  control,
  numeric,
  open,
  onToggle,
  title,
}: {
  control: Control<UpdateLabTestInput>;
  numeric: boolean;
  open: boolean;
  onToggle: () => void;
  title: string;
}) {
  return (
    <div className="rounded-lg border">
      <button
        type="button"
        className="flex w-full items-center justify-between px-4 py-3 text-sm font-medium"
        aria-expanded={open}
        onClick={onToggle}
      >
        {title}
        <ChevronDown className={cn("size-4 transition-transform", open && "rotate-180")} />
      </button>
      {open && (
        <div className="border-t p-4">
          <RangesEditor control={control} numeric={numeric} />
        </div>
      )}
    </div>
  );
}
