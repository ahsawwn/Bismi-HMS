import { ListChecks, Search } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Tabs, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { cn } from "@/shared/lib/utils";
import { LAB_CATEGORIES, TEST_FILTERS, type TestFilter } from "../../lib/lab-catalog";

export function CatalogToolbar({
  category,
  onCategory,
  counts,
  query,
  onQuery,
  filter,
  onFilter,
  selecting,
  onSelecting,
  canBulk,
}: {
  category: string;
  onCategory: (value: string) => void;
  counts: Record<string, number>;
  query: string;
  onQuery: (value: string) => void;
  filter: TestFilter;
  onFilter: (value: TestFilter) => void;
  selecting: boolean;
  onSelecting: (value: boolean) => void;
  canBulk: boolean;
}) {
  return (
    <div className="space-y-3">
      <Tabs value={category} onValueChange={onCategory}>
        <TabsList className="h-auto w-full flex-wrap justify-start">
          {["All", ...LAB_CATEGORIES].map((name) => (
            <TabsTrigger key={name} value={name} className="flex-none gap-1.5">
              {name}
              <span className="tabular rounded bg-muted px-1.5 text-[11px] text-muted-foreground">
                {counts[name] ?? 0}
              </span>
            </TabsTrigger>
          ))}
        </TabsList>
      </Tabs>
      <div className="flex flex-wrap items-center gap-2">
        <div className="relative min-w-56 flex-1">
          <Search className="absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            value={query}
            onChange={(event) => onQuery(event.target.value)}
            placeholder="Search by name or code…"
            aria-label="Search tests"
            className="pl-8"
          />
        </div>
        {canBulk && (
          <Button
            variant={selecting ? "secondary" : "outline"}
            size="sm"
            onClick={() => onSelecting(!selecting)}
          >
            <ListChecks /> {selecting ? "Done selecting" : "Select"}
          </Button>
        )}
      </div>
      <div className="flex flex-wrap gap-1.5" role="group" aria-label="Filter tests">
        {TEST_FILTERS.map((chip) => (
          <button
            key={chip.value}
            type="button"
            aria-pressed={filter === chip.value}
            onClick={() => onFilter(chip.value)}
            className={cn(
              "rounded-full border px-3 py-1 text-xs font-medium transition-colors",
              filter === chip.value
                ? "border-primary bg-primary text-primary-foreground"
                : "bg-background text-muted-foreground hover:bg-accent",
            )}
          >
            {chip.label}
          </button>
        ))}
      </div>
    </div>
  );
}
