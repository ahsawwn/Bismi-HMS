import type { Capability } from "@/features/auth/schemas/authSchema";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import { CAPABILITY_LABELS } from "../lib/capabilityLabels";

interface RolePermissionPickerProps {
  allowed: readonly Capability[];
  selected: readonly Capability[];
  onChange: (capability: Capability, checked: boolean) => void;
}

export function RolePermissionPicker({
  allowed,
  selected,
  onChange,
}: RolePermissionPickerProps) {
  return (
    <div className="grid gap-2 sm:grid-cols-2">
      {allowed.map((capability) => (
        <Label key={capability} className="flex items-center gap-2 text-sm font-normal">
          <Checkbox
            checked={selected.includes(capability)}
            disabled={capability === "authenticated"}
            onCheckedChange={(checked) => onChange(capability, checked === true)}
          />
          {CAPABILITY_LABELS[capability]}
        </Label>
      ))}
    </div>
  );
}
