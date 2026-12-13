import { useEffect, useState } from "react";

/**
 * Arrow/Enter/Tab/Esc navigation for an inline suggestion dropdown that sits
 * under a plain input the caller still owns (see NameSuggestionStrip,
 * DrugSuggestionStrip). The input keeps DOM focus the whole time — this only
 * listens for the keys the dropdown cares about, while it is open.
 *
 * Enter and Escape are swallowed (never reach the input); Tab is not, so a
 * pick on Tab still moves focus to the next field as the browser normally
 * would.
 */
export function useComboboxNav(itemCount: number, onSelect: (index: number) => void, open: boolean, onEscape: () => void): number {
  const [index, setIndex] = useState(0);

  useEffect(() => {
    setIndex(0);
  }, [itemCount]);

  useEffect(() => {
    if (!open || itemCount === 0) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "ArrowDown") {
        event.preventDefault();
        setIndex((current) => (current + 1) % itemCount);
      } else if (event.key === "ArrowUp") {
        event.preventDefault();
        setIndex((current) => (current - 1 + itemCount) % itemCount);
      } else if (event.key === "Enter") {
        event.preventDefault();
        onSelect(index);
      } else if (event.key === "Tab") {
        onSelect(index);
      } else if (event.key === "Escape") {
        event.preventDefault();
        onEscape();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, itemCount, index, onSelect, onEscape]);

  return index;
}
