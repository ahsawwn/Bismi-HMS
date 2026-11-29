import { useEffect, useRef } from "react";

import { Button } from "@/shared/components/ui/button";
import { DialogFooter } from "@/shared/components/ui/dialog";

/**
 * Sticky consult footer: Cancel left; Save draft (secondary) + Complete
 * consult (primary) right. Sits above the iOS home indicator and Android's
 * gesture/nav bar; buttons are 44px tall on phones and touch screens.
 * Keyboards (doctors' Chromebooks): Ctrl/⌘+S saves a draft, Ctrl/⌘+Enter
 * completes the consult.
 */
export function ConsultActionBar({
  locked,
  saving,
  savedLabel,
  onCancel,
  onSaveDraft,
  onComplete,
}: {
  locked: boolean;
  saving: boolean;
  savedLabel: string | null;
  onCancel: () => void;
  onSaveDraft: () => void;
  onComplete: () => void;
}) {
  const actions = useRef({ onSaveDraft, onComplete });
  actions.current = { onSaveDraft, onComplete };
  useEffect(() => {
    if (locked) return;
    const onKey = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.repeat) return;
      const key = event.key.toLowerCase();
      if (key !== "s" && key !== "enter") return;
      event.preventDefault();
      if (key === "s") actions.current.onSaveDraft();
      else actions.current.onComplete();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [locked]);

  return (
    <DialogFooter className="flex-col gap-2 pb-[max(1rem,env(safe-area-inset-bottom))] sm:flex-col">
      {!locked && (
        <div className="flex items-center justify-between gap-3 text-xs text-muted-foreground">
          <span className="hidden pointer-fine:sm:inline">
            <kbd className="font-sans">Ctrl+S</kbd> save draft · <kbd className="font-sans">Ctrl+Enter</kbd> complete
          </span>
          <span className="ml-auto tabular" aria-live="polite">
            {savedLabel}
          </span>
        </div>
      )}
      <div className="flex flex-col-reverse gap-2 sm:flex-row sm:items-center">
        <Button type="button" variant="outline" className="h-11 sm:h-9 sm:pointer-coarse:h-11" onClick={onCancel} disabled={saving}>
          {locked ? "Close" : "Cancel"}
        </Button>
        {!locked && (
          <div className="flex flex-col-reverse gap-2 sm:ml-auto sm:flex-row">
            <Button type="button" variant="secondary" className="h-11 sm:h-9 sm:pointer-coarse:h-11" loading={saving} onClick={onSaveDraft}>
              Save draft
            </Button>
            <Button type="button" className="h-11 sm:h-9 sm:pointer-coarse:h-11" loading={saving} onClick={onComplete}>
              Complete consult
            </Button>
          </div>
        )}
      </div>
    </DialogFooter>
  );
}
