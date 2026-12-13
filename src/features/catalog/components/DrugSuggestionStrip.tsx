import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";

import type { DrugOption } from "../api/catalogApi";
import { useDrugSearch, useRecordDrugPick } from "../hooks/useCatalog";

function label(drug: DrugOption): string {
  return [drug.name, drug.strength, drug.form].filter(Boolean).join(" ");
}

/**
 * Catalogue matches under a medicine name (brand prefix or generic). A pick
 * fills the name and any empty dose fields; free text stays allowed.
 */
export function DrugSuggestionStrip({
  query,
  pickedId,
  onPick,
}: {
  query: string;
  pickedId: number | null | undefined;
  onPick: (drug: DrugOption) => void;
}) {
  const drugs = useDrugSearch(pickedId ? "" : query);
  const record = useRecordDrugPick();
  const shown = (drugs.data ?? []).slice(0, 6);
  if (pickedId || shown.length === 0) return null;
  return (
    <div className="flex flex-wrap gap-1.5" aria-label="Medicine suggestions">
      {shown.map((drug) => (
        <Button
          key={drug.id}
          type="button"
          size="sm"
          variant="outline"
          className="h-7 gap-1.5 rounded-full px-2.5 text-xs font-normal"
          title={drug.genericName ?? undefined}
          onClick={() => {
            onPick(drug);
            record.mutate(drug.id);
          }}
        >
          {label(drug)}
          {drug.isPreferred && <Badge variant="secondary" className="h-4 px-1 text-[10px]">Preferred</Badge>}
        </Button>
      ))}
    </div>
  );
}
