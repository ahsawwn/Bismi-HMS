import { useEffect, type ReactNode } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { RotateCcw, Search } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { auditFilterSchema, type AuditFilter } from "../schemas/settingsSchema";

const EMPTY: AuditFilter = {};
const optionalText = { setValueAs: (value: unknown) => (value === "" ? undefined : String(value)) };

interface AuditLogFiltersProps {
  value: AuditFilter;
  onApply: (filter: AuditFilter) => void;
  onClear: () => void;
}

export function AuditLogFilters({ value, onApply, onClear }: AuditLogFiltersProps) {
  const form = useForm<AuditFilter>({
    resolver: zodResolver(auditFilterSchema),
    defaultValues: value,
    mode: "onBlur",
  });
  const errors = form.formState.errors;

  useEffect(() => {
    form.reset(value);
  }, [value, form]);

  function clear() {
    form.reset(EMPTY);
    onClear();
  }

  return (
    <form
      className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3"
      onSubmit={form.handleSubmit(onApply)}
    >
      <Filter label="Text" id="audit-query" error={errors.query?.message}>
        <Input
          id="audit-query"
          placeholder="Summary or entity id"
          aria-invalid={Boolean(errors.query)}
          {...form.register("query", optionalText)}
        />
      </Filter>
      <Filter label="Actor" id="audit-actor" error={errors.actor?.message}>
        <Input
          id="audit-actor"
          placeholder="username"
          aria-invalid={Boolean(errors.actor)}
          {...form.register("actor", optionalText)}
        />
      </Filter>
      <Filter label="Event" id="audit-event" error={errors.eventType?.message}>
        <Input
          id="audit-event"
          placeholder="e.g. invoice.issue"
          aria-invalid={Boolean(errors.eventType)}
          {...form.register("eventType", optionalText)}
        />
      </Filter>
      <Filter label="Entity" id="audit-entity" error={errors.entity?.message}>
        <Input
          id="audit-entity"
          placeholder="e.g. invoice"
          aria-invalid={Boolean(errors.entity)}
          {...form.register("entity", optionalText)}
        />
      </Filter>
      <Filter label="From" id="audit-from" error={errors.dateFrom?.message}>
        <Input
          id="audit-from"
          type="date"
          aria-invalid={Boolean(errors.dateFrom)}
          {...form.register("dateFrom", optionalText)}
        />
      </Filter>
      <Filter label="To" id="audit-to" error={errors.dateTo?.message}>
        <Input
          id="audit-to"
          type="date"
          aria-invalid={Boolean(errors.dateTo)}
          {...form.register("dateTo", optionalText)}
        />
      </Filter>
      <div className="flex items-end gap-2 sm:col-span-2 lg:col-span-3">
        <Button type="submit" size="sm" disabled={form.formState.isSubmitting}>
          <Search /> Apply filters
        </Button>
        <Button type="button" size="sm" variant="outline" onClick={clear}>
          <RotateCcw /> Clear
        </Button>
      </div>
    </form>
  );
}

function Filter({
  label,
  id,
  error,
  children,
}: {
  label: string;
  id: string;
  error?: string;
  children: ReactNode;
}) {
  return (
    <div className="space-y-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
      {error && <p role="alert" className="text-sm text-destructive">{error}</p>}
    </div>
  );
}
