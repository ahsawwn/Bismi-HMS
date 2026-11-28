import { Controller, type Control } from "react-hook-form";

import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import type { RoleFormValues } from "../schemas/roleSchema";

interface RoleActiveToggleProps {
  control: Control<RoleFormValues>;
}

export function RoleActiveToggle({ control }: RoleActiveToggleProps) {
  return (
    <Controller
      control={control}
      name="active"
      render={({ field }) => (
        <Label className="flex items-center gap-2 text-sm font-normal">
          <Checkbox
            checked={field.value}
            onCheckedChange={(checked) => field.onChange(checked === true)}
          />
          Available for new users
        </Label>
      )}
    />
  );
}
