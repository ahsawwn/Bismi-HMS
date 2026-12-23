import { useMemo, useState } from "react";
import { X } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { cn, formatMoney } from "@/shared/lib/utils";
import { LAB_CATEGORIES, canonicalCategory } from "../../lib/lab-catalog";
import type { LabTest } from "../../schemas/labSchema";
import { FormMessage } from "@/shared/components/ui/form";

const CATEGORY_TABS = ["All", ...LAB_CATEGORIES] as const;

export function ProfileTestPicker({
  tests,
  selectedIds,
  onChange,
  showPrices,
  error,
}: {
  tests: LabTest[];
  selectedIds: number[];
  onChange: (ids: number[]) => void;
  showPrices: boolean;
  error?: boolean;
}) {
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState<(typeof CATEGORY_TABS)[number]>("All");
  const normalized = query.trim().toLowerCase();
  const activeTests = useMemo(() => tests.filter((test) => test.active), [tests]);
  const available = useMemo(
    () =>
      activeTests
        .filter(
          (test) =>
            (category === "All" || canonicalCategory(test.category) === category) &&
            (test.name.toLowerCase().includes(normalized) ||
              (test.code ?? "").toLowerCase().includes(normalized)),
        )
        .sort((a, b) => a.name.localeCompare(b.name)),
    [activeTests, normalized, category],
  );

  function toggle(id: number, checked: boolean) {
    onChange(checked ? [...selectedIds, id] : selectedIds.filter((value) => value !== id));
  }

  function selectAllVisible() {
    const visibleIds = available.map((test) => test.id);
    onChange(Array.from(new Set([...selectedIds, ...visibleIds])));
  }

  function clearVisible() {
    const visibleIds = new Set(available.map((test) => test.id));
    onChange(selectedIds.filter((id) => !visibleIds.has(id)));
  }

  return (
    <div className="grid gap-1.5">
      <div className="flex items-center justify-between gap-2">
        <Label>Member tests</Label>
        <Badge variant="secondary">{selectedIds.length} selected</Badge>
      </div>
      <Input
        value={query}
        onChange={(event) => setQuery(event.target.value)}
        placeholder="Search by name or code…"
        aria-label="Search tests"
      />
      <div className="flex flex-wrap gap-1.5" role="tablist" aria-label="Filter by category">
        {CATEGORY_TABS.map((tab) => (
          <button
            key={tab}
            type="button"
            role="tab"
            aria-selected={category === tab}
            onClick={() => setCategory(tab)}
            className={cn(
              "rounded-full border px-2.5 py-1 text-xs font-medium transition-colors",
              category === tab
                ? "border-primary bg-primary text-primary-foreground"
                : "hover:bg-accent",
            )}
          >
            {tab}
          </button>
        ))}
      </div>
      <div className="flex items-center justify-between gap-2 text-xs text-muted-foreground">
        <span>
          {available.length} test{available.length === 1 ? "" : "s"}
          {category !== "All" ? ` in ${category}` : ""}
        </span>
        <div className="flex gap-2">
          <Button type="button" variant="link" size="sm" className="h-auto p-0 text-xs" onClick={selectAllVisible}>
            Select all{category !== "All" ? ` in ${category}` : ""}
          </Button>
          <Button type="button" variant="link" size="sm" className="h-auto p-0 text-xs" onClick={clearVisible}>
            Clear{category !== "All" ? ` ${category}` : " all"}
          </Button>
        </div>
      </div>
      <div className="max-h-56 space-y-1 overflow-y-auto rounded-md border p-2">
        {available.map((test) => (
          <label
            key={test.id}
            htmlFor={`profile-test-${test.id}`}
            className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 hover:bg-accent"
          >
            <Checkbox
              id={`profile-test-${test.id}`}
              checked={selectedIds.includes(test.id)}
              onCheckedChange={(checked) => toggle(test.id, checked === true)}
            />
            <span className="min-w-0 flex-1">
              <span className="block text-sm font-medium">
                {test.name}
                {test.code && (
                  <span className="ml-2 font-mono text-xs text-muted-foreground">{test.code}</span>
                )}
              </span>
              <span className="block text-xs text-muted-foreground">
                {[test.category, test.sampleType].filter(Boolean).join(" · ") || "General"}
              </span>
            </span>
            {showPrices && test.pricePaise != null && (
              <span className="tabular shrink-0 text-xs">{formatMoney(test.pricePaise)}</span>
            )}
          </label>
        ))}
        {available.length === 0 && (
          <p className="py-4 text-center text-sm text-muted-foreground">No active tests found.</p>
        )}
      </div>
      {selectedIds.length > 0 && (
        <div className="flex flex-wrap gap-1.5 pt-1" aria-label="Selected tests">
          {selectedIds.map((id) => {
            const test = tests.find((t) => t.id === id);
            if (!test) return null;
            return (
              <Badge key={id} variant="secondary" className="gap-1.5 py-1 pr-1">
                <span>{test.code ?? test.name}</span>
                {showPrices && test.pricePaise != null && (
                  <span className="tabular text-muted-foreground">{formatMoney(test.pricePaise)}</span>
                )}
                <button
                  type="button"
                  aria-label={`Remove ${test.name}`}
                  className="rounded p-0.5 hover:bg-background"
                  onClick={() => toggle(id, false)}
                >
                  <X className="size-3" />
                </button>
              </Badge>
            );
          })}
        </div>
      )}
      {error && <FormMessage>Pick at least two tests</FormMessage>}
    </div>
  );
}
