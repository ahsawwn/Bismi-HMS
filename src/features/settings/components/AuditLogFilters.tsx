import { useState, type ReactNode } from "react";
import { RotateCcw, Search } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { auditFilterSchema, type AuditFilter } from "../schemas/settingsSchema";

interface AuditLogFiltersProps {
  value: AuditFilter;
  onApply: (filter: AuditFilter) => void;
  onClear: () => void;
}

const EMPTY: AuditFilter = {};

export function AuditLogFilters({ value, onApply, onClear }: AuditLogFiltersProps) {
  const [draft, setDraft] = useState<AuditFilter>(value);
  const parsed = auditFilterSchema.safeParse(draft);

  function set<K extends keyof AuditFilter>(key: K, fieldValue: AuditFilter[K]): void {
    setDraft((current) => ({
      ...current,
      [key]: fieldValue || undefined,
    }));
  }

  return (
    <form
      className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3"
      onSubmit={(event) => {
        event.preventDefault();
        if (parsed.success) onApply(parsed.data);
      }}
    >
      <Filter label="Text" id="audit-query">
        <Input
          id="audit-query"
          value={draft.query ?? ""}
          onChange={(event) => set("query", event.target.value)}
          placeholder="Summary or entity id"
        />
      </Filter>
      <Filter label="Actor" id="audit-actor">
        <Input
          id="audit-actor"
          value={draft.actor ?? ""}
          onChange={(event) => set("actor", event.target.value)}
          placeholder="username"
        />
      </Filter>
      <Filter label="Event" id="audit-event">
        <Input
          id="audit-event"
          value={draft.eventType ?? ""}
          onChange={(event) => set("eventType", event.target.value)}
          placeholder="e.g. invoice.issued"
        />
      </Filter>
      <Filter label="Entity" id="audit-entity">
        <Input
          id="audit-entity"
          value={draft.entity ?? ""}
          onChange={(event) => set("entity", event.target.value)}
          placeholder="e.g. invoice"
        />
      </Filter>
      <Filter label="From" id="audit-from">
        <Input
          id="audit-from"
          type="date"
          value={draft.dateFrom ?? ""}
          onChange={(event) => set("dateFrom", event.target.value)}
        />
      </Filter>
      <Filter label="To" id="audit-to">
        <Input
          id="audit-to"
          type="date"
          value={draft.dateTo ?? ""}
          onChange={(event) => set("dateTo", event.target.value)}
        />
      </Filter>
      {!parsed.success && (
        <p role="alert" className="text-sm text-destructive sm:col-span-2 lg:col-span-3">
          {parsed.error.issues[0]?.message}
        </p>
      )}
      <div className="flex items-end gap-2 sm:col-span-2 lg:col-span-3">
        <Button type="submit" size="sm" disabled={!parsed.success}>
          <Search /> Apply filters
        </Button>
        <Button
          type="button"
          size="sm"
          variant="outline"
          onClick={() => {
            setDraft(EMPTY);
            onClear();
          }}
        >
          <RotateCcw /> Clear
        </Button>
      </div>
    </form>
  );
}

function Filter({
  label,
  id,
  children,
}: {
  label: string;
  id: string;
  children: ReactNode;
}) {
  return (
    <div className="space-y-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
    </div>
  );
}
