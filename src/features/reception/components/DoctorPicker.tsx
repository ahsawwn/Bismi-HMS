import { CheckCircle2, Stethoscope } from "lucide-react";
import { RadioGroup as RadioGroupPrimitive } from "radix-ui";

import type { AvailableDoctor } from "@/features/doctors/schemas/doctorSchema";
import { RadioGroup } from "@/shared/components/ui/radio-group";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";

interface DoctorPickerProps {
  id: string;
  doctors: AvailableDoctor[];
  value: number;
  loading: boolean;
  invalid: boolean;
  onChange: (doctorId: number) => void;
}

function dutyTone(doctor: AvailableDoctor): string {
  if (doctor.availableNow) return "text-emerald-700 dark:text-emerald-400";
  return doctor.statusNote === "Not checked in" ? "text-muted-foreground" : "text-destructive";
}

/** One card per doctor in a scrolling row; arrow keys move between them. */
export function DoctorPicker({ id, doctors, value, loading, invalid, onChange }: DoctorPickerProps) {
  if (loading) {
    return (
      <div className="flex gap-3">
        {[0, 1, 2].map((key) => <Skeleton key={key} className="h-24 w-48 shrink-0 rounded-lg" />)}
      </div>
    );
  }
  return (
    <RadioGroup
      id={id}
      aria-label="Doctor"
      aria-invalid={invalid}
      orientation="horizontal"
      value={value ? String(value) : ""}
      onValueChange={(next) => onChange(Number(next))}
      className="-m-1 flex gap-3 overflow-x-auto p-1 pb-2"
    >
      {doctors.map((doctor) => (
        <RadioGroupPrimitive.Item
          key={doctor.id}
          value={String(doctor.id)}
          disabled={!doctor.onDuty}
          className={cn(
            "relative flex w-48 shrink-0 flex-col items-start gap-0.5 rounded-lg border bg-card p-3 text-left text-sm outline-none transition-colors hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-60 disabled:hover:bg-card data-[state=checked]:border-primary data-[state=checked]:bg-primary/5",
            invalid && "border-destructive/60",
          )}
        >
          <Stethoscope className="mb-1 size-4 text-muted-foreground" aria-hidden="true" />
          <span className="w-full truncate font-medium">{doctor.name}</span>
          <span className="w-full truncate text-xs text-muted-foreground">{doctor.specialty || "General"}</span>
          <span className={cn("w-full truncate text-xs font-medium", dutyTone(doctor))}>
            {doctor.statusNote ?? (doctor.onDuty ? "On duty" : "Off duty")}
          </span>
          <RadioGroupPrimitive.Indicator className="absolute top-3 right-3 text-primary">
            <CheckCircle2 className="size-4" aria-hidden="true" />
          </RadioGroupPrimitive.Indicator>
        </RadioGroupPrimitive.Item>
      ))}
    </RadioGroup>
  );
}
