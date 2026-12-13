import { useState } from "react";
import { Check, ChevronsUpDown, Droplets } from "lucide-react";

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
import { cn } from "@/shared/lib/utils";
import { useIvFluids } from "../hooks/useIv";
import type { IvFluid } from "../schemas/ivSchema";

/**
 * Doctor-only IV fluid picker: type "NS" and pick "Normal Saline (NS) ·
 * 500ml · default 100 ml/hr". Prices are shown here on purpose — see the
 * migration note on `iv_fluids` — and nowhere else in the IV flow.
 */
export function IvFluidPicker({
  value,
  onSelect,
}: {
  value: IvFluid | null;
  onSelect: (fluid: IvFluid) => void;
}) {
  const [open, setOpen] = useState(false);
  const fluids = useIvFluids();

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button
          type="button"
          variant="outline"
          role="combobox"
          aria-expanded={open}
          className="w-full justify-between font-normal"
        >
          <span className="flex items-center gap-2 truncate">
            <Droplets className="h-4 w-4 shrink-0 text-muted-foreground" />
            {value ? `${value.name} (${value.shortName})` : "Search IV fluid… e.g. NS"}
          </span>
          <ChevronsUpDown className="h-4 w-4 shrink-0 opacity-50" />
        </Button>
      </PopoverTrigger>
      <PopoverContent className="w-[--radix-popover-trigger-width] p-0" align="start">
        <Command>
          <CommandInput placeholder="Search fluids…" />
          <CommandList>
            <CommandEmpty>{fluids.isPending ? "Loading…" : "No fluid found."}</CommandEmpty>
            <CommandGroup>
              {(fluids.data ?? []).map((fluid) => (
                <CommandItem
                  key={fluid.id}
                  value={`${fluid.name} ${fluid.shortName}`}
                  onSelect={() => {
                    onSelect(fluid);
                    setOpen(false);
                  }}
                >
                  <Check
                    className={cn("mr-2 h-4 w-4", value?.id === fluid.id ? "opacity-100" : "opacity-0")}
                  />
                  <div className="flex min-w-0 flex-1 flex-col">
                    <span className="truncate">
                      {fluid.name} ({fluid.shortName})
                    </span>
                    <span className="text-xs text-muted-foreground">
                      {[
                        fluid.defaultVolumeMl ? `${fluid.defaultVolumeMl}ml` : null,
                        fluid.defaultRateMlHr ? `default ${fluid.defaultRateMlHr} ml/hr` : null,
                      ]
                        .filter(Boolean)
                        .join(" · ")}
                    </span>
                  </div>
                  <span className="ml-2 shrink-0 tabular text-xs text-muted-foreground">
                    {formatMoney(fluid.pricePaise)}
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
