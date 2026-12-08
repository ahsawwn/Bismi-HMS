import { Badge } from "@/shared/components/ui/badge";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { categoryLabel } from "../lib/permissionLabels";
import type { Permission, PermissionCategory } from "../schemas/permissionSchema";

export function PermissionMatrix({
  categories,
  isChecked,
  disabled,
  onToggle,
}: {
  categories: PermissionCategory[];
  isChecked: (name: string) => boolean;
  disabled: boolean;
  onToggle: (permission: Permission, checked: boolean) => void;
}) {
  return (
    <div className="space-y-4">
      {categories.map((group) => (
        <fieldset key={group.category} className="rounded-lg border p-3">
          <legend className="px-1 text-sm font-semibold">{categoryLabel(group.category)}</legend>
          <ul className="space-y-2">
            {group.permissions.map((permission) => {
              const id = `perm-${permission.name}`;
              return (
                <li key={permission.name} className="flex items-center gap-2">
                  <Checkbox
                    id={id}
                    checked={isChecked(permission.name)}
                    disabled={disabled}
                    onCheckedChange={(value) => onToggle(permission, value === true)}
                  />
                  <label htmlFor={id} className="flex-1 text-sm">{permission.displayName}</label>
                  {permission.sensitive && <Badge variant="outline">Sensitive</Badge>}
                </li>
              );
            })}
          </ul>
        </fieldset>
      ))}
    </div>
  );
}
