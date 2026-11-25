import type { ComponentType } from "react";
import type { Table } from "@tanstack/react-table";
import { Check, PlusCircle } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";

export interface FacetedFilterOption {
  label: string;
  value: string;
  icon?: ComponentType<{ className?: string }>;
}

export interface FacetedFilterConfig {
  columnId: string;
  title: string;
  options: FacetedFilterOption[];
}

interface DataTableFacetedFilterProps<TData> {
  table: Table<TData>;
  config: FacetedFilterConfig;
}

export function DataTableFacetedFilter<TData>({
  table,
  config,
}: DataTableFacetedFilterProps<TData>) {
  const column = table.getColumn(config.columnId);
  if (!column) return null;

  const selected = new Set<string>(
    (column.getFilterValue() as string[] | undefined) ?? [],
  );

  function toggle(value: string) {
    const next = new Set(selected);
    if (next.has(value)) {
      next.delete(value);
    } else {
      next.add(value);
    }
    column?.setFilterValue(next.size ? Array.from(next) : undefined);
  }

  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="outline" size="sm" className="h-8 border-dashed">
          <PlusCircle />
          {config.title}
          {selected.size > 0 && (
            <>
              <span className="text-muted-foreground">({selected.size})</span>
            </>
          )}
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" className="w-52">
        <DropdownMenuLabel>{config.title}</DropdownMenuLabel>
        <DropdownMenuSeparator />
        {config.options.map((option) => (
          <DropdownMenuCheckboxItem
            key={option.value}
            checked={selected.has(option.value)}
            onCheckedChange={() => toggle(option.value)}
            onSelect={(event) => event.preventDefault()}
          >
            <span className="flex items-center gap-2">
              {option.icon && <option.icon className="size-4" />}
              {option.label}
            </span>
          </DropdownMenuCheckboxItem>
        ))}
        <DropdownMenuSeparator />
        <div className="flex items-center gap-2 px-2 py-1 text-xs text-muted-foreground">
          <Check className="size-3" /> filters apply immediately
        </div>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
