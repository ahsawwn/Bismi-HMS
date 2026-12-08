import { X } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { formatMoney } from "@/shared/lib/utils";
import type { LabProfile, LabTest } from "../../schemas/labSchema";
import { profileSavings } from "./browse";
import type { TestSelection } from "./useTestSelection";

/** What is picked: tests, then profiles marked "(profile)", each removable. */
export function SelectionChips({
  tests,
  profiles,
  selection,
  showPrices,
}: {
  tests: LabTest[] | undefined;
  profiles: LabProfile[] | undefined;
  selection: TestSelection;
  showPrices: boolean;
}) {
  const pickedProfiles = selection.profileIds
    .map((id) => profiles?.find((p) => p.id === id))
    .filter((p): p is LabProfile => !!p);
  const pickedTests = selection.testIds
    .map((id) => tests?.find((t) => t.id === id))
    .filter((t): t is LabTest => !!t && !selection.covered.has(t.id));
  if (pickedTests.length + pickedProfiles.length === 0) {
    return <p className="text-sm text-muted-foreground">Nothing added yet. Tap “Add” on a test or a profile card.</p>;
  }
  return (
    <div className="flex flex-wrap gap-1.5" aria-label="Selected tests">
      {pickedTests.map((test) => (
        <Chip
          key={`t${test.id}`}
          label={test.name}
          price={showPrices ? test.pricePaise ?? 0 : null}
          onRemove={() => selection.removeTest(test.id)}
        />
      ))}
      {pickedProfiles.map((profile) => (
        <Chip
          key={`p${profile.id}`}
          label={`${profile.name} (profile)`}
          price={showPrices ? profileSavings(profile, selection.priceOf).bundlePaise : null}
          onRemove={() => selection.removeProfile(profile.id)}
          variant="default"
        />
      ))}
    </div>
  );
}

function Chip({
  label,
  price,
  onRemove,
  variant = "secondary",
}: {
  label: string;
  price: number | null;
  onRemove: () => void;
  variant?: "default" | "secondary";
}) {
  return (
    <Badge variant={variant} className="h-7 gap-1.5 pr-1 pl-2.5 text-xs">
      <span>{label}</span>
      {price !== null && <span className="tabular opacity-80">{formatMoney(price)}</span>}
      <button
        type="button"
        onClick={onRemove}
        aria-label={`Remove ${label}`}
        className="rounded-full p-0.5 hover:bg-background/30"
      >
        <X className="size-3" />
      </button>
    </Badge>
  );
}
