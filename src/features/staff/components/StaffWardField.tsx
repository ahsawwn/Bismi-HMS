import { Controller, useWatch, type Control } from "react-hook-form";

import { useWards } from "@/features/ipd/hooks/useIpd";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import type { CreateStaffInput } from "../schemas/staffSchema";

const NONE = "none";

/**
 * Nurses only: the ward their phone login is scoped to. A nurse login cannot
 * be created until its staff record has one.
 */
export function StaffWardField({ control, id }: { control: Control<CreateStaffInput>; id: string }) {
  const role = useWatch({ control, name: "role" });
  const wards = useWards();
  if (role !== "nurse") return null;
  const active = (wards.data ?? []).filter((ward) => ward.active);
  return (
    <div className="space-y-2">
      <Label htmlFor={id}>Assigned ward</Label>
      <Controller
        control={control}
        name="assignedWardId"
        render={({ field }) => (
          <Select
            value={field.value === null ? NONE : String(field.value)}
            onValueChange={(value) => field.onChange(value === NONE ? null : Number(value))}
          >
            <SelectTrigger id={id}><SelectValue placeholder="Pick a ward" /></SelectTrigger>
            <SelectContent>
              <SelectItem value={NONE}>No ward yet</SelectItem>
              {active.map((ward) => (
                <SelectItem key={ward.id} value={String(ward.id)}>{ward.name}</SelectItem>
              ))}
            </SelectContent>
          </Select>
        )}
      />
      <p className="text-sm text-muted-foreground">
        The nurse's phone shows only this ward's beds and patients.
      </p>
    </div>
  );
}
