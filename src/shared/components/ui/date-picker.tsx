import * as React from "react";
import { endOfDay, format, isValid, parseISO, startOfDay } from "date-fns";
import { CalendarIcon } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Calendar } from "@/shared/components/ui/calendar";
import { Popover, PopoverContent, PopoverTrigger } from "@/shared/components/ui/popover";
import { cn } from "@/shared/lib/utils";

/** "2025-11-28" → Date (local), or undefined when blank/invalid. */
export function parseIsoDate(value: string | null | undefined): Date | undefined {
  if (!value) return undefined;
  const date = parseISO(value);
  return isValid(date) ? date : undefined;
}

export const toIsoDate = (date: Date) => format(date, "yyyy-MM-dd");
export const formatDisplayDate = (value: string) => {
  const date = parseIsoDate(value);
  return date ? format(date, "dd MMM yyyy") : value;
};

/**
 * shadcn date picker: a Button showing "28 Nov 2025" that opens a Calendar in a
 * Popover. Values are ISO `YYYY-MM-DD` strings (or null). Esc closes; Enter
 * selects the focused day. `minDate="today"` disables past days,
 * `maxDate="today"` future ones. `yearDropdown` adds month/year selects (for
 * dates of birth); `clearable` adds a Clear button for optional fields.
 */
export function DatePicker({
  id,
  value,
  onChange,
  placeholder = "Pick a date",
  disabled,
  minDate,
  maxDate,
  yearDropdown,
  clearable,
  className,
  "aria-invalid": ariaInvalid,
}: {
  id?: string;
  value: string | null;
  onChange: (value: string | null) => void;
  placeholder?: string;
  disabled?: boolean;
  minDate?: Date | "today";
  maxDate?: Date | "today";
  yearDropdown?: boolean;
  clearable?: boolean;
  className?: string;
  "aria-invalid"?: boolean;
}) {
  const [open, setOpen] = React.useState(false);
  const selected = parseIsoDate(value);
  const min = minDate === "today" ? startOfDay(new Date()) : minDate;
  const max = maxDate === "today" ? endOfDay(new Date()) : maxDate;
  const disabledDays = [
    ...(min ? [{ before: min }] : []),
    ...(max ? [{ after: max }] : []),
  ];

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <button
          id={id}
          type="button"
          disabled={disabled}
          aria-invalid={ariaInvalid}
          className={cn(
            "flex h-11 sm:h-9 sm:pointer-coarse:h-11 w-full items-center gap-2 rounded-md border border-input bg-transparent px-3 text-left text-sm shadow-xs outline-none transition-[color,box-shadow] dark:bg-input/30",
            "focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
            "disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive",
            !selected && "text-muted-foreground",
            className,
          )}
        >
          <CalendarIcon className="size-4 shrink-0 opacity-60" />
          <span className="tabular">{selected ? format(selected, "dd MMM yyyy") : placeholder}</span>
        </button>
      </PopoverTrigger>
      <PopoverContent className="w-auto p-2" align="start">
        <Calendar
          mode="single"
          autoFocus
          selected={selected}
          defaultMonth={selected ?? min ?? max}
          disabled={disabledDays.length ? disabledDays : undefined}
          captionLayout={yearDropdown ? "dropdown" : "label"}
          startMonth={yearDropdown ? new Date(1900, 0) : undefined}
          endMonth={yearDropdown ? (max ?? new Date(new Date().getFullYear() + 10, 11)) : undefined}
          onSelect={(date) => {
            onChange(date ? toIsoDate(date) : null);
            setOpen(false);
          }}
        />
        {clearable && value && (
          <div className="flex justify-end border-t pt-2">
            <Button
              type="button"
              size="sm"
              variant="ghost"
              onClick={() => {
                onChange(null);
                setOpen(false);
              }}
            >
              Clear
            </Button>
          </div>
        )}
      </PopoverContent>
    </Popover>
  );
}
