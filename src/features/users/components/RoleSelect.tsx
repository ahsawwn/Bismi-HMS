import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "@/shared/components/ui/select";
import { useRoles } from "@/features/roles/hooks/useRoles";
import type { RoleDefinition } from "@/features/roles/schemas/roleSchema";

interface RoleSelectProps {
  value: string;
  onChange: (role: RoleDefinition) => void;
}

export function RoleSelect({ value, onChange }: RoleSelectProps) {
  const roles = useRoles();
  const options = roles.data?.filter((role) => role.active || role.code === value) ?? [];

  return (
    <Select
      value={value}
      onValueChange={(next) => {
        const role = options.find((item) => item.code === next);
        if (role) onChange(role);
      }}
    >
      <SelectTrigger>
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        {options.map((role) => (
          <SelectItem key={role.code} value={role.code}>{role.label}</SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
