import { useState } from "react";
import { BedDouble, Pencil, Search } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { Tabs, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { cn, formatMoney } from "@/shared/lib/utils";
import type { Admission, Bed } from "../schemas/ipdSchema";

const STATUS = {
  available: { badge: "active", label: "Available", icon: "bg-emerald-500/10 text-emerald-700 dark:text-emerald-400" },
  occupied: { badge: "pending", label: "Occupied", icon: "bg-amber-500/10 text-amber-700 dark:text-amber-400" },
  maintenance: { badge: "inactive", label: "Maintenance", icon: "bg-muted text-muted-foreground" },
} as const;

interface BedGridProps {
  beds: Bed[];
  admissions: Admission[];
  isLoading: boolean;
  /** Absent when the user may not manage beds. */
  onEdit?: (bed: Bed) => void;
}

/** Beds as cards grouped by ward, with the patient in each occupied bed. */
export function BedGrid({ beds, admissions, isLoading, onEdit }: BedGridProps) {
  const [query, setQuery] = useState("");
  const [status, setStatus] = useState("all");
  const patientIn = new Map(
    admissions.filter((item) => item.status === "admitted").map((item) => [item.bedId, item.patientName]),
  );
  const needle = query.trim().toLowerCase();
  const wards = new Map<string, Bed[]>();
  for (const bed of beds) {
    if (status !== "all" && bed.status !== status) continue;
    if (![bed.bedNumber, bed.wardName, patientIn.get(bed.id)].some((text) => text?.toLowerCase().includes(needle))) continue;
    wards.set(bed.wardName, [...(wards.get(bed.wardName) ?? []), bed]);
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center gap-3">
        <div className="relative w-full sm:w-80">
          <Search className="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
          <Input aria-label="Search beds" placeholder="Search bed, ward or patient…" value={query}
            onChange={(event) => setQuery(event.target.value)} className="pl-10" />
        </div>
        <Tabs value={status} onValueChange={setStatus}>
          <TabsList aria-label="Bed status">
            <TabsTrigger value="all">All</TabsTrigger>
            {Object.entries(STATUS).map(([value, item]) => <TabsTrigger key={value} value={value}>{item.label}</TabsTrigger>)}
          </TabsList>
        </Tabs>
      </div>
      {isLoading ? (
        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
          {[0, 1, 2, 3].map((key) => <Skeleton key={key} className="h-32 rounded-xl" />)}
        </div>
      ) : wards.size === 0 ? (
        <p className="rounded-xl border border-dashed p-8 text-center text-sm text-muted-foreground">No beds match.</p>
      ) : (
        [...wards.entries()].map(([ward, list]) => (
          <section key={ward} aria-label={ward} className="space-y-3">
            <h2 className="text-lg font-semibold">
              {ward} <span className="tabular text-sm font-normal text-muted-foreground">{list.length} {list.length === 1 ? "bed" : "beds"}</span>
            </h2>
            <ul className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
              {list.map((bed) => <BedCard key={bed.id} bed={bed} patient={patientIn.get(bed.id)} onEdit={onEdit} />)}
            </ul>
          </section>
        ))
      )}
    </div>
  );
}

function BedCard({ bed, patient, onEdit }: { bed: Bed; patient?: string; onEdit?: (bed: Bed) => void }) {
  const status = STATUS[bed.status];
  return (
    <li className="space-y-3 rounded-xl border border-border/60 bg-card p-5 shadow-card">
      <div className="flex items-start gap-3">
        <span className={cn("flex size-10 shrink-0 items-center justify-center rounded-md", status.icon)}>
          <BedDouble className="size-5" aria-hidden="true" />
        </span>
        <div className="min-w-0 flex-1">
          <p className="truncate font-semibold">{bed.bedNumber}</p>
          <p className="truncate text-xs text-muted-foreground">{patient ?? (bed.notes || "No patient")}</p>
        </div>
        {onEdit && (
          <Button variant="ghost" size="icon-sm" aria-label={`Edit bed ${bed.bedNumber}`} onClick={() => onEdit(bed)}>
            <Pencil />
          </Button>
        )}
      </div>
      <div className="flex items-center justify-between gap-2">
        <StatusBadge status={status.badge} label={status.label} />
        {bed.dailyRatePaise !== undefined && (
          <span className="tabular text-sm">
            {formatMoney(bed.dailyRatePaise)} <span className="text-xs text-muted-foreground">/ day</span>
          </span>
        )}
      </div>
    </li>
  );
}
