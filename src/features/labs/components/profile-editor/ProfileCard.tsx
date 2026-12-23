import { Copy, Layers3 } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { cn, formatMoney } from "@/shared/lib/utils";
import { bundleSavings } from "../../lib/lab-profile-form";
import type { LabProfile } from "../../schemas/labSchema";

/** Profile card: name, code, test count and — for billing roles — the bundle saving. */
export function ProfileCard({
  profile,
  sumPaise,
  showPrices,
  testNames,
  onOpen,
  onDuplicate,
}: {
  profile: LabProfile;
  sumPaise: number;
  showPrices: boolean;
  testNames: string[];
  onOpen?: () => void;
  onDuplicate?: () => void;
}) {
  const price = profile.pricePaise ?? 0;
  const { saved, percent } = bundleSavings(sumPaise, price);
  return (
    <div
      className={cn(
        "relative rounded-xl border border-border/60 bg-card shadow-card transition-colors",
        onOpen && "hover:bg-accent/50",
        !profile.active && "opacity-60",
      )}
    >
      {onDuplicate && (
        <Button
          type="button"
          variant="ghost"
          size="icon-sm"
          className="absolute right-2 top-2 z-10"
          aria-label={`Duplicate ${profile.name}`}
          onClick={(event) => {
            event.stopPropagation();
            onDuplicate();
          }}
        >
          <Copy className="size-3.5" />
        </Button>
      )}
      <button
        type="button"
        onClick={onOpen}
        disabled={!onOpen}
        className={cn(
          "flex w-full flex-col gap-3 rounded-xl p-5 text-left",
          onOpen && "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
        )}
      >
        <div className="flex items-start justify-between gap-3">
          <div className="flex min-w-0 items-start gap-2.5 pr-8">
            <Layers3 className="mt-0.5 size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
            <div className="min-w-0">
              <p className="truncate font-semibold leading-tight">{profile.name}</p>
              <div className="mt-1 flex flex-wrap items-center gap-1.5 text-xs text-muted-foreground">
                {profile.code && (
                  <span className="rounded bg-muted px-1.5 py-0.5 font-mono text-[11px] text-foreground">{profile.code}</span>
                )}
                <span>{profile.testCount} tests</span>
                {!profile.active && <Badge variant="outline" className="text-[11px]">Inactive</Badge>}
              </div>
            </div>
          </div>
          {showPrices && (
            <div className="shrink-0 text-right">
              {price > 0 && sumPaise > price && (
                <p className="tabular text-xs text-muted-foreground line-through">{formatMoney(sumPaise)}</p>
              )}
              <p className="tabular font-semibold">{formatMoney(price > 0 ? price : sumPaise)}</p>
            </div>
          )}
        </div>
        <p className="line-clamp-2 text-xs text-muted-foreground">{testNames.join(" · ")}</p>
        {showPrices && (
          <div>
            {price === 0 ? (
              <Badge variant="outline" className="text-[11px]">No bundle price · tests billed separately</Badge>
            ) : saved > 0 ? (
              <Badge className="text-[11px]">Saves {formatMoney(saved)} ({percent}%)</Badge>
            ) : saved < 0 ? (
              <Badge variant="destructive" className="text-[11px]">Costs {formatMoney(-saved)} more than the tests</Badge>
            ) : (
              <Badge variant="secondary" className="text-[11px]">Same as the tests separately</Badge>
            )}
          </div>
        )}
      </button>
    </div>
  );
}
