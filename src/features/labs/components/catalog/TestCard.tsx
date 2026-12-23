import { Calculator, Hash, ToggleLeft, Type } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { cn, formatMoney } from "@/shared/lib/utils";
import { canonicalCategory } from "../../lib/lab-catalog";
import type { LabTest } from "../../schemas/labSchema";

function TypeIcon({ test }: { test: LabTest }) {
  const Icon = test.formula
    ? Calculator
    : test.resultType === "numeric"
      ? Hash
      : test.resultType === "positive_negative"
        ? ToggleLeft
        : Type;
  return <Icon className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />;
}

/** One catalog row: name, code pill, category, price and definition badges. */
export function TestCard({
  test,
  active,
  showPrice,
  selecting,
  checked,
  onOpen,
  onCheck,
}: {
  test: LabTest;
  active: boolean;
  showPrice: boolean;
  selecting: boolean;
  checked: boolean;
  onOpen: () => void;
  onCheck: (checked: boolean) => void;
}) {
  const category = canonicalCategory(test.category) ?? test.category;
  return (
    <div
      role="button"
      tabIndex={0}
      aria-current={active ? "true" : undefined}
      onClick={() => (selecting ? onCheck(!checked) : onOpen())}
      onKeyDown={(event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          if (selecting) onCheck(!checked);
          else onOpen();
        }
      }}
      className={cn(
        "flex cursor-pointer items-start gap-3 rounded-lg border border-border/60 bg-card p-4 text-left shadow-card transition-colors",
        "hover:bg-accent/50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
        active && "border-primary bg-primary/5",
        !test.active && "opacity-60",
      )}
    >
      {selecting && (
        <Checkbox
          checked={checked}
          aria-label={`Select ${test.name}`}
          onClick={(event) => event.stopPropagation()}
          onCheckedChange={(next) => onCheck(next === true)}
          className="mt-0.5"
        />
      )}
      <TypeIcon test={test} />
      <div className="min-w-0 flex-1 space-y-1.5">
        <div className="flex items-start justify-between gap-2">
          <p className="truncate font-semibold leading-tight">{test.name}</p>
          {showPrice && test.pricePaise != null && (
            <span className="tabular shrink-0 text-sm font-medium">{formatMoney(test.pricePaise)}</span>
          )}
        </div>
        <div className="flex flex-wrap items-center gap-1.5 text-xs text-muted-foreground">
          {test.code && (
            <span className="rounded bg-muted px-1.5 py-0.5 font-mono text-[11px] text-foreground">
              {test.code}
            </span>
          )}
          <span>{category ?? "Uncategorised"}</span>
          {test.sampleType && <span>· {test.sampleType}</span>}
        </div>
        <div className="flex flex-wrap gap-1">
          <Badge variant={test.ranges.length ? "secondary" : "outline"} className="text-[11px]">
            {test.ranges.length ? `${test.ranges.length} ranges` : "No ranges"}
          </Badge>
          {test.formula && <Badge className="text-[11px]">Calculated</Badge>}
          <Badge variant={test.isExternal ? "outline" : "secondary"} className="text-[11px]">
            {test.isExternal ? "IDC" : "In-house"}
          </Badge>
          {!test.active && <Badge variant="outline" className="text-[11px]">Inactive</Badge>}
        </div>
      </div>
    </div>
  );
}
