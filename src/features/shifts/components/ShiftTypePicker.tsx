import { Controller, type Control } from "react-hook-form";

import { Label } from "@/shared/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/shared/components/ui/radio-group";
import { Skeleton } from "@/shared/components/ui/skeleton";
import type { OpenShiftInput, ShiftDefinition } from "../schemas/shiftSchema";

interface ShiftTypePickerProps {
  control: Control<OpenShiftInput>;
  definitions: ShiftDefinition[];
  isPending: boolean;
  isError: boolean;
  errorMessage?: string;
}

export function ShiftTypePicker({
  control,
  definitions,
  isPending,
  isError,
  errorMessage,
}: ShiftTypePickerProps) {
  if (isPending) return <Skeleton className="h-12 w-full" />;
  if (isError) {
    return <p className="text-sm text-destructive">{errorMessage ?? "Could not load shift types"}</p>;
  }
  if (definitions.length === 0) {
    return (
      <p className="text-sm text-muted-foreground">
        No active shift types. Ask an administrator to add one in Settings.
      </p>
    );
  }

  return (
    <Controller
      control={control}
      name="shiftType"
      render={({ field }) => (
        <RadioGroup
          value={field.value}
          onValueChange={field.onChange}
          className="grid grid-cols-2 gap-2 sm:grid-cols-3"
        >
          {definitions.map((definition) => (
            <Label
              key={definition.id}
              htmlFor={`shift-${definition.code}`}
              className="flex min-w-0 cursor-pointer items-center gap-2 rounded-md border p-3 text-sm font-normal has-[:checked]:border-primary has-[:checked]:bg-primary/5"
            >
              <RadioGroupItem value={definition.code} id={`shift-${definition.code}`} />
              <span className="truncate">{definition.label}</span>
            </Label>
          ))}
        </RadioGroup>
      )}
    />
  );
}
