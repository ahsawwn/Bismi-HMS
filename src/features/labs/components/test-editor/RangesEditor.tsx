import { Controller, useFieldArray, type Control } from "react-hook-form";
import { Plus, Trash2 } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { RANGE_PRESETS, monthsToYears, newRange, numberOrNull, yearsToMonths } from "../../lib/lab-test-form";
import { RANGE_GENDERS, type UpdateLabTestInput } from "../../schemas/labSchema";

type RangeField = "ageMinMonths" | "ageMaxMonths" | "minValue" | "maxValue" | "textRange" | "unit";

const trimOrNull = (raw: string) => raw.trim() || null;

function Cell({
  control,
  index,
  field,
  placeholder,
}: {
  control: Control<UpdateLabTestInput>;
  index: number;
  field: RangeField;
  placeholder: string;
}) {
  const isAge = field === "ageMinMonths" || field === "ageMaxMonths";
  const isNumber = field === "minValue" || field === "maxValue";
  return (
    <Controller
      control={control}
      name={`ranges.${index}.${field}`}
      render={({ field: f }) => (
        <Input
          aria-label={placeholder}
          placeholder={placeholder}
          className="h-10"
          inputMode={isAge || isNumber ? "decimal" : undefined}
          defaultValue={
            isAge ? monthsToYears(f.value as number | null) : f.value == null ? "" : String(f.value)
          }
          onBlur={(event) => {
            const raw = event.target.value;
            f.onChange(isAge ? yearsToMonths(raw) : isNumber ? numberOrNull(raw) : trimOrNull(raw));
            f.onBlur();
          }}
        />
      )}
    />
  );
}

export function RangesEditor({
  control,
  numeric,
}: {
  control: Control<UpdateLabTestInput>;
  numeric: boolean;
}) {
  const { fields, append, remove } = useFieldArray({ control, name: "ranges" });

  return (
    <div className="space-y-2">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <Label>Reference ranges</Label>
        <div className="flex flex-wrap gap-1.5">
          {RANGE_PRESETS.map((preset) => (
            <Button
              key={preset.label}
              type="button"
              size="sm"
              variant="outline"
              onClick={() => append({ ...preset.range })}
            >
              {preset.label}
            </Button>
          ))}
          <Button type="button" size="sm" variant="secondary" onClick={() => append(newRange())}>
            <Plus /> Range
          </Button>
        </div>
      </div>
      {fields.length === 0 ? (
        <p className="text-sm text-muted-foreground">
          No structured ranges. The free-text reference range is shown instead.
        </p>
      ) : (
        <div className="space-y-2">
          <p className="text-xs text-muted-foreground">Ages in years; leave blank for any.</p>
          {fields.map((row, index) => (
            <div key={row.id} className="grid grid-cols-2 items-center gap-2 sm:grid-cols-7">
              <Controller
                control={control}
                name={`ranges.${index}.gender`}
                render={({ field }) => (
                  <Select
                    value={field.value ?? "any"}
                    onValueChange={(value) => field.onChange(value === "any" ? null : value)}
                  >
                    <SelectTrigger aria-label="Gender" className="h-10 w-full">
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectItem value="any">Any gender</SelectItem>
                      {RANGE_GENDERS.map((g) => (
                        <SelectItem key={g} value={g} className="capitalize">
                          {g}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                )}
              />
              <Cell control={control} index={index} field="ageMinMonths" placeholder="Age from" />
              <Cell control={control} index={index} field="ageMaxMonths" placeholder="Age to" />
              {numeric ? (
                <>
                  <Cell control={control} index={index} field="minValue" placeholder="Min" />
                  <Cell control={control} index={index} field="maxValue" placeholder="Max" />
                </>
              ) : (
                <div className="col-span-2">
                  <Cell control={control} index={index} field="textRange" placeholder="Options a/b/c" />
                </div>
              )}
              <Cell control={control} index={index} field="unit" placeholder="Unit" />
              <Button type="button" size="icon" variant="ghost" aria-label="Remove range" onClick={() => remove(index)}>
                <Trash2 />
              </Button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
