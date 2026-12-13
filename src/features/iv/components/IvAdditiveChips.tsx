import { X } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { useIvAdditives } from "../hooks/useIv";
import type { IvAdditiveInput } from "../schemas/ivSchema";

/** One-tap chips for the fluid's common pairs, plus the additives already
 * on this order (removable). */
export function IvAdditiveChips({
  commonAdditiveIds,
  added,
  onAdd,
  onRemove,
}: {
  commonAdditiveIds: number[];
  added: IvAdditiveInput[];
  onAdd: (additive: IvAdditiveInput) => void;
  onRemove: (index: number) => void;
}) {
  const additives = useIvAdditives();
  const addedIds = new Set(added.map((item) => item.additiveId).filter((id): id is number => id != null));
  const suggestions = (additives.data ?? []).filter(
    (item) => commonAdditiveIds.includes(item.id) && !addedIds.has(item.id),
  );

  if (suggestions.length === 0 && added.length === 0) return null;

  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {added.map((item, index) => (
        <Badge key={`${item.name}-${index}`} variant="secondary" className="gap-1 pr-1">
          {item.name}
          {item.dose ? ` ${item.dose}` : ""}
          <Button
            type="button"
            variant="ghost"
            size="icon"
            aria-label={`Remove ${item.name}`}
            className="h-4 w-4 rounded-full p-0 hover:bg-transparent"
            onClick={() => onRemove(index)}
          >
            <X className="h-3 w-3" />
          </Button>
        </Badge>
      ))}
      {suggestions.map((additive) => (
        <Button
          key={additive.id}
          type="button"
          variant="outline"
          size="sm"
          className="h-7 gap-1 px-2 text-xs"
          onClick={() =>
            onAdd({ additiveId: additive.id, name: additive.name, dose: additive.defaultDose })
          }
        >
          + {additive.name}
          {additive.defaultDose ? ` ${additive.defaultDose}` : ""}
        </Button>
      ))}
    </div>
  );
}
