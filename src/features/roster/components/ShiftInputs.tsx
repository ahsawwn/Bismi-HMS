import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { SHIFT_DEFAULT_TIMES, SHIFT_LABEL } from "../lib/week";
import { SHIFT_TYPES, type ShiftType } from "../schemas/rosterSchema";

export interface ShiftValue {
  shiftType: ShiftType;
  startTime: string | null;
  endTime: string | null;
}

/** Shift type + start/end, used by the cell editor and bulk assign. */
export function ShiftInputs({
  idPrefix,
  value,
  onChange,
  error,
}: {
  idPrefix: string;
  value: ShiftValue;
  onChange: (next: ShiftValue) => void;
  error?: string;
}) {
  const isOff = value.shiftType === "off";
  const pickShift = (shiftType: ShiftType) => {
    const times = SHIFT_DEFAULT_TIMES[shiftType];
    onChange({ shiftType, startTime: times?.[0] ?? null, endTime: times?.[1] ?? null });
  };

  return (
    <div className="grid gap-4 sm:grid-cols-3">
      <div className="flex flex-col gap-1.5">
        <Label htmlFor={`${idPrefix}-shift`}>Shift</Label>
        <Select value={value.shiftType} onValueChange={(v) => pickShift(v as ShiftType)}>
          <SelectTrigger id={`${idPrefix}-shift`}><SelectValue /></SelectTrigger>
          <SelectContent>
            {SHIFT_TYPES.map((shift) => (
              <SelectItem key={shift} value={shift}>{SHIFT_LABEL[shift]}</SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
      <div className="flex flex-col gap-1.5">
        <Label htmlFor={`${idPrefix}-start`}>Start</Label>
        <Input
          id={`${idPrefix}-start`}
          type="time"
          disabled={isOff}
          value={value.startTime ?? ""}
          onChange={(e) => onChange({ ...value, startTime: e.target.value || null })}
        />
      </div>
      <div className="flex flex-col gap-1.5">
        <Label htmlFor={`${idPrefix}-end`}>End</Label>
        <Input
          id={`${idPrefix}-end`}
          type="time"
          disabled={isOff}
          value={value.endTime ?? ""}
          onChange={(e) => onChange({ ...value, endTime: e.target.value || null })}
        />
      </div>
      {error && <p role="alert" className="mt-1.5 text-sm text-destructive sm:col-span-3">{error}</p>}
    </div>
  );
}
