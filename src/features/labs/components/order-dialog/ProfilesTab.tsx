import { Badge } from "@/shared/components/ui/badge";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { formatMoney } from "@/shared/lib/utils";
import type { LabProfile } from "../../schemas/labSchema";

export function ProfilesTab({
  profiles,
  selectedIds,
  onToggle,
  showPrices,
}: {
  profiles: LabProfile[];
  selectedIds: number[];
  onToggle: (id: number, checked: boolean) => void;
  showPrices: boolean;
}) {
  return (
    <div className="max-h-72 space-y-1 overflow-y-auto rounded-md border p-2">
      {profiles.length === 0 && (
        <p className="py-4 text-center text-sm text-muted-foreground">No active profiles found.</p>
      )}
      {profiles.map((profile) => (
        <label
          key={profile.id}
          htmlFor={`lab-profile-${profile.id}`}
          className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 hover:bg-accent"
        >
          <Checkbox
            id={`lab-profile-${profile.id}`}
            checked={selectedIds.includes(profile.id)}
            onCheckedChange={(checked) => onToggle(profile.id, checked === true)}
          />
          <span className="min-w-0 flex-1">
            <span className="block text-sm font-medium">{profile.name}</span>
            {profile.description && (
              <span className="block truncate text-xs text-muted-foreground">{profile.description}</span>
            )}
          </span>
          <Badge variant="secondary" className="shrink-0">
            {profile.testCount} test{profile.testCount === 1 ? "" : "s"}
          </Badge>
          {showPrices && (profile.pricePaise ?? 0) > 0 && (
            <span className="tabular shrink-0 text-sm">{formatMoney(profile.pricePaise ?? 0)}</span>
          )}
        </label>
      ))}
    </div>
  );
}
