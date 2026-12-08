import { Check, Plus } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { cn, formatMoney } from "@/shared/lib/utils";
import type { LabProfile } from "../../schemas/labSchema";
import { profileSavings } from "./browse";
import type { TestSelection } from "./useTestSelection";

/** Profiles as cards; a tap adds (or removes) the whole profile as one item. */
export function ProfileCardGrid({
  profiles,
  selection,
  showPrices,
  readOnly,
}: {
  profiles: LabProfile[];
  selection: TestSelection;
  showPrices: boolean;
  readOnly: boolean;
}) {
  if (profiles.length === 0) {
    return <p className="py-8 text-center text-sm text-muted-foreground">No profiles match.</p>;
  }
  return (
    <div className="grid gap-2 sm:grid-cols-2">
      {profiles.map((profile) => {
        const added = selection.hasProfile(profile.id);
        const { sumPaise, bundlePaise, savedPaise, percent } = profileSavings(profile, selection.priceOf);
        return (
          <button
            key={profile.id}
            type="button"
            disabled={readOnly}
            aria-pressed={added}
            onClick={() => (added ? selection.removeProfile(profile.id) : selection.addProfile(profile.id))}
            className={cn(
              "flex flex-col gap-1.5 rounded-lg border p-3 text-left transition-colors hover:bg-accent/50 disabled:cursor-default",
              added && "border-primary bg-primary/5",
            )}
          >
            <span className="flex items-start gap-2">
              <span className="min-w-0 flex-1 text-sm font-semibold">{profile.name}</span>
              {!readOnly && (added ? <Check className="size-4 text-primary" /> : <Plus className="size-4 text-muted-foreground" />)}
            </span>
            <span className="text-xs text-muted-foreground">{profile.testCount} tests</span>
            {showPrices && (
              <span className="flex flex-wrap items-center gap-2">
                {savedPaise > 0 && (
                  <span className="tabular text-xs text-muted-foreground line-through">{formatMoney(sumPaise)}</span>
                )}
                <span className="tabular text-sm font-semibold">{formatMoney(bundlePaise)}</span>
                {savedPaise > 0 && (
                  <Badge className="text-[11px]">Saves {formatMoney(savedPaise)} ({percent}%)</Badge>
                )}
              </span>
            )}
          </button>
        );
      })}
    </div>
  );
}
