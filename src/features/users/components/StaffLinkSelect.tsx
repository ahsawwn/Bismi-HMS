import type { RoleProfile } from "@/features/auth/schemas/authSchema";
import type { Staff } from "@/features/staff/schemas/staffSchema";
import { LinkedSelect } from "./LinkedSelect";

interface StaffLinkSelectProps {
  roleProfile: RoleProfile | undefined;
  staff: Staff[];
  value: number | null | undefined;
  onChange: (value: number | null) => void;
  error?: string;
}

/**
 * Staff link for user dialogs. A nurse login is ward-scoped through its staff
 * record, so for nurses only nurse staff with an assigned ward are offered and
 * the link is required (the server refuses it otherwise).
 */
export function StaffLinkSelect({ roleProfile, staff, value, onChange, error }: StaffLinkSelectProps) {
  const active = staff.filter((member) => member.active);
  if (roleProfile !== "nurse") {
    return (
      <LinkedSelect
        label="Linked staff (optional)"
        placeholder="No staff link"
        value={value}
        items={active.map((member) => ({ id: member.id, label: `${member.name} · ${member.role}` }))}
        onChange={onChange}
        allowNone
      />
    );
  }
  const nurses = active.filter((member) => member.role === "nurse" && member.assignedWardId !== null);
  return (
    <div className="space-y-1.5">
      <LinkedSelect
        label="Nurse staff record"
        placeholder="Choose nurse"
        value={value}
        items={nurses.map((member) => ({ id: member.id, label: member.name }))}
        onChange={onChange}
        error={error}
      />
      <p className="text-sm text-muted-foreground">
        {nurses.length === 0
          ? "No nurse has a ward yet. Add one in Settings → Staff (role Nurse, with an assigned ward)."
          : "The phone app shows only that nurse's assigned ward."}
      </p>
    </div>
  );
}
