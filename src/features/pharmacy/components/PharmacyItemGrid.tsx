import { useState } from "react";
import { Pencil, Pill, Search } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Tabs, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { cn, formatMoney } from "@/shared/lib/utils";
import type { PharmacyItem } from "../schemas/pharmacySchema";

const PAGE = 24;
const GRID = "grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4";
const isLow = (item: PharmacyItem) => item.stockQty <= item.reorderLevel;

interface PharmacyItemGridProps {
  items: PharmacyItem[];
  isLoading: boolean;
  /** Absent when the user may not manage items. */
  onEdit?: (item: PharmacyItem) => void;
}

/** Stock as cards; low items are marked and can be filtered. */
export function PharmacyItemGrid({ items, isLoading, onEdit }: PharmacyItemGridProps) {
  const [query, setQuery] = useState("");
  const [show, setShow] = useState("all");
  const [limit, setLimit] = useState(PAGE);
  const needle = query.trim().toLowerCase();
  const rows = items.filter(
    (item) =>
      (show === "all" || isLow(item)) &&
      [item.name, item.form, item.strength].some((text) => text?.toLowerCase().includes(needle)),
  );

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-3">
        <div className="relative w-full sm:w-80">
          <Search className="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
          <Input aria-label="Search items" placeholder="Search items…" value={query} className="pl-10"
            onChange={(event) => { setQuery(event.target.value); setLimit(PAGE); }} />
        </div>
        <Tabs value={show} onValueChange={(value) => { setShow(value); setLimit(PAGE); }}>
          <TabsList aria-label="Stock level">
            <TabsTrigger value="all">All</TabsTrigger>
            <TabsTrigger value="low">Low stock</TabsTrigger>
          </TabsList>
        </Tabs>
        <span className="tabular text-sm text-muted-foreground">{rows.length} items</span>
      </div>
      {isLoading ? (
        <div className={GRID}>{[0, 1, 2, 3].map((key) => <Skeleton key={key} className="h-36 rounded-xl" />)}</div>
      ) : rows.length === 0 ? (
        <p className="rounded-xl border border-dashed p-8 text-center text-sm text-muted-foreground">No items match.</p>
      ) : (
        <ul className={GRID}>
          {rows.slice(0, limit).map((item) => <ItemCard key={item.id} item={item} onEdit={onEdit} />)}
        </ul>
      )}
      {rows.length > limit && (
        <Button variant="outline" className="mx-auto flex" onClick={() => setLimit(limit + PAGE)}>
          Show more ({rows.length - limit})
        </Button>
      )}
    </div>
  );
}

function ItemCard({ item, onEdit }: { item: PharmacyItem; onEdit?: (item: PharmacyItem) => void }) {
  const low = isLow(item);
  return (
    <li className={cn("flex flex-col gap-3 rounded-xl border border-border/60 bg-card p-5 shadow-card", !item.active && "opacity-60")}>
      <div className="flex items-start gap-3">
        <span className={cn("flex size-10 shrink-0 items-center justify-center rounded-md", low ? "bg-destructive/10 text-destructive" : "bg-primary/10 text-primary")}>
          <Pill className="size-5" aria-hidden="true" />
        </span>
        <div className="min-w-0 flex-1">
          <p className="truncate font-semibold" title={item.name}>{item.name}</p>
          <p className="truncate text-xs text-muted-foreground">{[item.form, item.strength].filter(Boolean).join(" · ") || "—"}</p>
        </div>
        {onEdit && (
          <Button size="icon-sm" variant="ghost" aria-label={`Edit ${item.name}`} onClick={() => onEdit(item)}>
            <Pencil />
          </Button>
        )}
      </div>
      <div className="mt-auto flex items-end justify-between gap-2">
        <div>
          <p className={cn("tabular text-lg leading-6 font-semibold", low && "text-destructive")}>{item.stockQty} {item.unit}</p>
          <p className="tabular text-xs text-muted-foreground">{formatMoney(item.salePricePaise)}</p>
        </div>
        <div className="flex gap-1">
          {low && <Badge variant="destructive">Low</Badge>}
          {!item.active && <Badge variant="outline">Inactive</Badge>}
        </div>
      </div>
    </li>
  );
}
