import { useState, type ReactNode } from "react";
import { ChevronDown, HandCoins } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import { cn } from "@/shared/lib/utils";

/**
 * The collapsible "Compensation" block inside the doctor and staff edit dialogs.
 * It saves on its own button, never with the outer form, so Enter inside it is
 * swallowed instead of submitting the dialog.
 */
export function CompensationSection({
  summary,
  effectiveFrom,
  children,
}: {
  summary: string;
  effectiveFrom: string | null;
  children: ReactNode;
}) {
  const [open, setOpen] = useState(false);
  return (
    <section
      className="rounded-md border"
      onKeyDown={(event) => {
        if (event.key === "Enter" && (event.target as HTMLElement).tagName === "INPUT") event.preventDefault();
      }}
    >
      <Button
        type="button"
        variant="ghost"
        className="h-auto w-full justify-between px-3 py-2.5"
        aria-expanded={open}
        onClick={() => setOpen((value) => !value)}
      >
        <span className="flex items-center gap-2 text-left">
          <HandCoins className="text-muted-foreground" />
          <span>
            <span className="block text-sm font-medium">Compensation</span>
            <span className="block text-xs font-normal text-muted-foreground">{summary}</span>
          </span>
        </span>
        <ChevronDown className={cn("transition-transform", open && "rotate-180")} />
      </Button>
      {open && (
        <div className="space-y-4 border-t p-3">
          {children}
          <p className="text-xs text-muted-foreground">
            New rates apply from today; earlier days keep the rate they had
            {effectiveFrom ? ` (current since ${effectiveFrom})` : ""}.
          </p>
        </div>
      )}
    </section>
  );
}

export function ToggleRow({
  id,
  checked,
  onChange,
  label,
  hint,
}: {
  id: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  label: string;
  hint?: string;
}) {
  return (
    <div className="flex items-start gap-2.5">
      <Checkbox id={id} checked={checked} onCheckedChange={(value) => onChange(value === true)} className="mt-0.5" />
      <div className="space-y-0.5">
        <Label htmlFor={id}>{label}</Label>
        {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
      </div>
    </div>
  );
}
