import { useMemo, useState } from "react";
import { Layers3, Search } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Tabs, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { LabProfileDialog } from "./LabProfileDialog";
import { ProfileCard } from "./profile-editor/ProfileCard";
import { useLabProfiles, useLabTests } from "../hooks/useLabs";
import type { LabProfile } from "../schemas/labSchema";

type StatusFilter = "active" | "inactive" | "all";

export function LabProfilesPanel({
  profiles,
  canManage,
  canViewBilling,
}: {
  profiles: ReturnType<typeof useLabProfiles>;
  canManage: boolean;
  canViewBilling: boolean;
  showAddButton?: boolean;
}) {
  const tests = useLabTests();
  const [editing, setEditing] = useState<LabProfile | null>(null);
  const [duplicating, setDuplicating] = useState<LabProfile | null>(null);
  const [query, setQuery] = useState("");
  const [status, setStatus] = useState<StatusFilter>("active");
  const byId = useMemo(() => new Map((tests.data ?? []).map((t) => [t.id, t])), [tests.data]);
  const visible = useMemo(() => {
    const q = query.trim().toLowerCase();
    return (profiles.data ?? []).filter(
      (p) =>
        (status === "all" || p.active === (status === "active")) &&
        (!q || p.name.toLowerCase().includes(q) || (p.code ?? "").toLowerCase().includes(q)),
    );
  }, [profiles.data, query, status]);

  if (profiles.isPending) {
    return (
      <div className="grid gap-3 md:grid-cols-2">
        {Array.from({ length: 4 }, (_, i) => <Skeleton key={i} className="h-32" />)}
      </div>
    );
  }
  if (profiles.data?.length === 0) {
    return (
      <EmptyState
        icon={Layers3}
        title="No lab profiles yet"
        description={canManage ? "Group tests into reusable panels with a bundle price." : "Ask a manager to add profiles."}
        action={canManage ? <LabProfileDialog /> : undefined}
      />
    );
  }

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-2">
        <div className="relative min-w-56 flex-1">
          <Search className="absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            className="pl-8"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search profiles by name or code…"
            aria-label="Search profiles"
          />
        </div>
        <Tabs value={status} onValueChange={(v) => setStatus(v as StatusFilter)}>
          <TabsList>
            <TabsTrigger value="active">Active</TabsTrigger>
            <TabsTrigger value="inactive">Inactive</TabsTrigger>
            <TabsTrigger value="all">All</TabsTrigger>
          </TabsList>
        </Tabs>
      </div>
      <div className="grid gap-3 md:grid-cols-2">
        {visible.map((profile) => {
          const members = profile.testIds.map((id) => byId.get(id)).filter((t) => t !== undefined);
          return (
            <ProfileCard
              key={profile.id}
              profile={profile}
              showPrices={canViewBilling}
              sumPaise={members.reduce((sum, t) => sum + (t.pricePaise ?? 0), 0)}
              testNames={members.map((t) => t.code ?? t.name)}
              onOpen={canManage ? () => setEditing(profile) : undefined}
              onDuplicate={canManage ? () => setDuplicating(profile) : undefined}
            />
          );
        })}
      </div>
      {visible.length === 0 && (
        <p className="rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground">
          No profiles match.
        </p>
      )}
      {editing && (
        <LabProfileDialog
          key={editing.id}
          profile={editing}
          open
          onOpenChange={(next) => { if (!next) setEditing(null); }}
        />
      )}
      {duplicating && (
        <LabProfileDialog
          key={`duplicate-${duplicating.id}`}
          duplicateFrom={duplicating}
          open
          onOpenChange={(next) => { if (!next) setDuplicating(null); }}
        />
      )}
    </div>
  );
}
