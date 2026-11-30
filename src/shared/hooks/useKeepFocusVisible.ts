import { useEffect } from "react";

/** Android runs its own caret scroll ~160ms after the keyboard resize. */
const AFTER_IME_SCROLL_MS = 400;

/**
 * Keeps the focused field clear of a dialog's sticky footer when the soft
 * keyboard opens. Android only scrolls the caret line into view and ignores
 * scroll padding, so the rest of the field ends up under the footer.
 */
export function useKeepFocusVisible(enabled: boolean): void {
  useEffect(() => {
    const viewport = window.visualViewport;
    if (!enabled || !viewport) return;
    let debounce: number | null = null;
    const reveal = () => {
      if (debounce) window.clearTimeout(debounce);
      debounce = window.setTimeout(() => {
        const active = document.activeElement;
        if (!(active instanceof HTMLElement) || !active.matches("input, textarea")) return;
        if (active.closest('[data-slot="dialog-content"]')) active.scrollIntoView({ block: "nearest" });
      }, AFTER_IME_SCROLL_MS);
    };
    viewport.addEventListener("resize", reveal);
    // Moving between fields keeps the keyboard open, so no resize fires.
    document.addEventListener("focusin", reveal);
    return () => {
      viewport.removeEventListener("resize", reveal);
      document.removeEventListener("focusin", reveal);
      if (debounce) window.clearTimeout(debounce);
    };
  }, [enabled]);
}
