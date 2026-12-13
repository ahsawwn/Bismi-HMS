import { Button } from "@/shared/components/ui/button";

import { useNameSuggestions } from "../hooks/useCatalog";

/** Completes the last word of a name from the common-names list. */
export function NameSuggestionStrip({
  value,
  gender,
  onPick,
}: {
  value: string;
  gender: string | null;
  onPick: (next: string) => void;
}) {
  const names = useNameSuggestions(value, gender === "male" || gender === "female" ? gender : null);
  const words = value.trimEnd().split(/\s+/);
  const last = (words[words.length - 1] ?? "").toLowerCase();
  const shown = (names.data ?? []).filter((item) => item.name.toLowerCase() !== last).slice(0, 5);
  if (!value.trim() || shown.length === 0) return null;
  return (
    <div className="flex flex-wrap gap-1.5" aria-label="Name suggestions">
      {shown.map((item) => (
        <Button
          key={item.id}
          type="button"
          size="sm"
          variant="outline"
          className="h-7 rounded-full px-2.5 text-xs font-normal"
          onClick={() => onPick([...words.slice(0, -1), item.name].join(" ") + " ")}
        >
          {item.name}
        </Button>
      ))}
    </div>
  );
}
