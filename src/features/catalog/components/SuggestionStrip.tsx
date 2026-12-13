import { Button } from "@/shared/components/ui/button";

import type { SuggestionCategory } from "../api/catalogApi";
import { useRecordSuggestionPick, useSuggestions } from "../hooks/useCatalog";

/** The line being typed: phrases match it, and a pick replaces it. */
function lastLine(value: string): string {
  return value.split("\n").pop() ?? "";
}

function withPick(value: string, phrase: string): string {
  const lines = value.split("\n");
  lines[lines.length - 1] = phrase;
  return lines.join("\n");
}

/**
 * Library phrases under a consult text field, best first. Matches the line
 * being typed; a tap puts the phrase on that line and counts the pick.
 */
export function SuggestionStrip({
  category,
  value,
  onChange,
  disabled,
}: {
  category: SuggestionCategory;
  value: string;
  onChange: (next: string) => void;
  disabled?: boolean;
}) {
  const typed = lastLine(value).trim();
  const suggestions = useSuggestions(category, typed, !disabled);
  const pick = useRecordSuggestionPick();
  const shown = (suggestions.data ?? []).filter((item) => item.text.toLowerCase() !== typed.toLowerCase());
  if (disabled || shown.length === 0) return null;
  return (
    <div className="flex flex-wrap gap-1.5" aria-label="Suggestions">
      {shown.map((item) => (
        <Button
          key={item.id}
          type="button"
          size="sm"
          variant="outline"
          className="h-7 rounded-full px-2.5 text-xs font-normal"
          onClick={() => {
            onChange(withPick(value, item.text));
            pick.mutate(item.id);
          }}
        >
          {item.text}
        </Button>
      ))}
    </div>
  );
}
