import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import type { StaffRoster } from "../schemas/rosterSchema";

/** Multi-select list of active staff with a "select all" row. */
export function StaffChecklist({
  staff,
  selected,
  onChange,
}: {
  staff: StaffRoster[];
  selected: number[];
  onChange: (ids: number[]) => void;
}) {
  const all = staff.length > 0 && selected.length === staff.length;
  const toggle = (id: number, on: boolean) =>
    onChange(on ? [...selected, id] : selected.filter((value) => value !== id));

  return (
    <div className="rounded-md border">
      <label className="flex items-center gap-2 border-b px-3 py-2 text-sm font-medium">
        <Checkbox
          checked={all ? true : selected.length > 0 ? "indeterminate" : false}
          onCheckedChange={(on) => onChange(on === true ? staff.map((s) => s.staffId) : [])}
        />
        All staff <span className="tabular text-muted-foreground">({selected.length}/{staff.length})</span>
      </label>
      <div className="max-h-48 overflow-y-auto p-1">
        {staff.map((person) => (
          <div key={person.staffId} className="flex items-center gap-2 rounded px-2 py-1.5 hover:bg-accent">
            <Checkbox
              id={`bulk-staff-${person.staffId}`}
              checked={selected.includes(person.staffId)}
              onCheckedChange={(on) => toggle(person.staffId, on === true)}
            />
            <Label htmlFor={`bulk-staff-${person.staffId}`} className="flex-1 font-normal">
              {person.staffName}
              <span className="ml-1.5 text-xs capitalize text-muted-foreground">{person.staffRole}</span>
            </Label>
          </div>
        ))}
      </div>
    </div>
  );
}
