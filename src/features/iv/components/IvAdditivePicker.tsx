import { useState } from "react";
import { PlusCircle } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/shared/components/ui/command";
import { Popover, PopoverContent, PopoverTrigger } from "@/shared/components/ui/popover";
import { formatMoney } from "@/shared/lib/utils";
import { useIvAdditives } from "../hooks/useIv";
import type { IvAdditive, IvAdditiveInput } from "../schemas/ivSchema";

/**
 * Doctor-only additive picker: type "KCl", pick it, and its default dose
 * autofills. A name with no catalog match is still added as a custom
 * additive (price 0 — only a catalog match prices an additive).
 */
export function IvAdditivePicker({
  onAdd,
  excludeIds,
}: {
  onAdd: (additive: IvAdditiveInput) => void;
  excludeIds: number[];
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const additives = useIvAdditives();
  const options = (additives.data ?? []).filter((item) => !excludeIds.includes(item.id));

  const pick = (additive: IvAdditive) => {
    onAdd({ additiveId: additive.id, name: additive.name, dose: additive.defaultDose });
    setQuery("");
    setOpen(false);
  };

  const addCustom = () => {
    const name = query.trim();
    if (!name) return;
    onAdd({ additiveId: null, name, dose: null });
    setQuery("");
    setOpen(false);
  };

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button type="button" variant="outline" size="sm" className="gap-1.5">
          <PlusCircle className="h-4 w-4" /> Add additive
        </Button>
      </PopoverTrigger>
      <PopoverContent className="w-72 p-0" align="start">
        <Command>
          <CommandInput placeholder="Search additives…" value={query} onValueChange={setQuery} />
          <CommandList>
            <CommandEmpty className="p-2">
              {query.trim() ? (
                <Button type="button" variant="ghost" size="sm" className="w-full justify-start" onClick={addCustom}>
                  <PlusCircle className="h-4 w-4" /> Add &quot;{query.trim()}&quot; as custom additive
                </Button>
              ) : additives.isPending ? (
                <span className="text-sm text-muted-foreground">Loading…</span>
              ) : (
                <span className="text-sm text-muted-foreground">No additive found.</span>
              )}
            </CommandEmpty>
            <CommandGroup>
              {options.map((additive) => (
                <CommandItem
                  key={additive.id}
                  value={`${additive.name} ${additive.shortName}`}
                  onSelect={() => pick(additive)}
                >
                  <div className="flex min-w-0 flex-1 flex-col">
                    <span className="truncate">{additive.name}</span>
                    <span className="text-xs text-muted-foreground">
                      {additive.defaultDose ?? "—"}
                    </span>
                  </div>
                  <span className="ml-2 shrink-0 tabular text-xs text-muted-foreground">
                    {formatMoney(additive.pricePaise)}
                  </span>
                </CommandItem>
              ))}
            </CommandGroup>
          </CommandList>
        </Command>
      </PopoverContent>
    </Popover>
  );
}
