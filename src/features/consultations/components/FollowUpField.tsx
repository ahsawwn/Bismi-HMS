import { useState } from "react";
import { addDays, addMonths, addWeeks, startOfDay } from "date-fns";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { DatePicker, formatDisplayDate, toIsoDate } from "@/shared/components/ui/date-picker";
import { Label } from "@/shared/components/ui/label";
import { FormMessage } from "@/shared/components/ui/form";

const CHIPS: { label: string; date: (today: Date) => Date }[] = [
  { label: "Tomorrow", date: (t) => addDays(t, 1) },
  { label: "In 3 days", date: (t) => addDays(t, 3) },
  { label: "In 1 week", date: (t) => addWeeks(t, 1) },
  { label: "In 2 weeks", date: (t) => addWeeks(t, 2) },
  { label: "In 1 month", date: (t) => addMonths(t, 1) },
];

function chipFor(value: string | null): string | null {
  if (!value) return null;
  const today = startOfDay(new Date());
  return CHIPS.find((chip) => toIsoDate(chip.date(today)) === value)?.label ?? "Custom";
}

/**
 * Optional follow-up. Unchecked (the default) saves `null`; checked shows quick
 * chips plus a "Custom" calendar that disallows past dates.
 */
export function FollowUpField({
  id,
  value,
  onChange,
  disabled,
  error,
}: {
  id: string;
  value: string | null;
  onChange: (value: string | null) => void;
  disabled?: boolean;
  error?: string;
}) {
  const [checked, setChecked] = useState(false);
  const [customOpen, setCustomOpen] = useState(false);
  // A stored date (loaded after mount) always shows the section.
  const needed = checked || value !== null;
  const custom = customOpen || chipFor(value) === "Custom";
  const active = custom ? "Custom" : chipFor(value);

  function toggle(next: boolean) {
    setChecked(next);
    if (!next) {
      setCustomOpen(false);
      onChange(null);
    }
  }

  return (
    <div className="space-y-2">
      <div className="flex min-h-11 items-center gap-2 sm:min-h-0">
        <Checkbox
          id={`${id}-needed`}
          className="relative after:absolute after:-inset-4 sm:after:inset-0"
          checked={needed}
          onCheckedChange={(checked) => toggle(checked === true)}
          disabled={disabled}
        />
        <Label htmlFor={`${id}-needed`} className="flex-1 self-stretch sm:flex-none">
          Needs follow-up
        </Label>
      </div>
      {needed && (
        <div className="space-y-2 pl-6">
          <div className="flex flex-wrap gap-1.5" role="group" aria-label="Follow-up in">
            {CHIPS.map((chip) => (
              <Button
                key={chip.label}
                type="button"
                size="sm"
                className="h-11 px-4 sm:h-8 sm:px-3 sm:pointer-coarse:h-11 sm:pointer-coarse:px-4"
                variant={active === chip.label ? "default" : "outline"}
                aria-pressed={active === chip.label}
                disabled={disabled}
                onClick={() => {
                  setCustomOpen(false);
                  onChange(toIsoDate(chip.date(startOfDay(new Date()))));
                }}
              >
                {chip.label}
              </Button>
            ))}
            <Button
              type="button"
              size="sm"
              className="h-11 px-4 sm:h-8 sm:px-3 sm:pointer-coarse:h-11 sm:pointer-coarse:px-4"
              variant={active === "Custom" ? "default" : "outline"}
              aria-pressed={active === "Custom"}
              disabled={disabled}
              onClick={() => setCustomOpen(true)}
            >
              Custom
            </Button>
          </div>
          {custom && (
            <DatePicker
              id={id}
              value={value}
              onChange={onChange}
              minDate="today"
              disabled={disabled}
              aria-invalid={Boolean(error)}
              className="sm:max-w-xs"
            />
          )}
          {value && !custom && (
            <p className="text-xs text-muted-foreground tabular">
              Follow-up on {formatDisplayDate(value)}
            </p>
          )}
          {error && <FormMessage>{error}</FormMessage>}
        </div>
      )}
    </div>
  );
}
