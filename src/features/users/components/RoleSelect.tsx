import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import type { Role } from "@/features/auth/schemas/authSchema";

interface RoleSelectProps {
  value: Role;
  onChange: (role: Role) => void;
}

export function RoleSelect({ value, onChange }: RoleSelectProps) {
  return (
    <Select value={value} onValueChange={(next) => onChange(next as Role)}>
      <SelectTrigger>
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="admin">Admin</SelectItem>
        <SelectItem value="reception">Reception</SelectItem>
        <SelectItem value="doctor">Doctor</SelectItem>
        <SelectItem value="lab">Lab</SelectItem>
        <SelectItem value="pharmacy">Pharmacy</SelectItem>
        <SelectItem value="accountant">Accountant</SelectItem>
      </SelectContent>
    </Select>
  );
}
