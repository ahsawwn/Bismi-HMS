import { useEffect, useRef } from "react";

import { Button } from "@/shared/components/ui/button";
import { DialogFooter } from "@/shared/components/ui/dialog";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/shared/components/ui/tooltip";

/**
 * Sticky consult footer: Cancel left; Save draft (secondary) + Complete
 * consult (primary) right. Phones: Complete on its own row above the other
 * two, so the bar leaves room for the fields above the soft keyboard. Sits above the iOS home indicator and Android's
 * gesture/nav bar; buttons are 44px tall on phones and touch screens.
 * Keyboards (doctors' Chromebooks): Ctrl/⌘+S saves a draft, Ctrl/⌘+Enter
 * completes the consult.
 */
export function ConsultActionBar({
  locked,
  saving,
  savedLabel,
  completeDisabledReason,
  /** Shown only to a role in `vitals.waiver_roles`, only while vitals are
   * actually missing; never rendered (not even disabled) for anyone else. */
  onWaiveVitals,
  onCancel,
  onSaveDraft,
  onComplete,
}: {
  locked: boolean;
  saving: boolean;
  savedLabel: string | null;
  /** Set to disable "Complete consult" with a tooltip (e.g. vitals missing); never hidden. */
  completeDisabledReason?: string | null;
  onWaiveVitals?: () => void;
  onCancel: () => void;
  onSaveDraft: () => void;
  onComplete: () => void;
}) {
  const actions = useRef({ onSaveDraft, onComplete });
  actions.current = { onSaveDraft, onComplete };
  const completeDisabled = Boolean(completeDisabledReason);
  useEffect(() => {
    if (locked) return;
    const onKey = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.repeat) return;
      const key = event.key.toLowerCase();
      if (key !== "s" && key !== "enter") return;
      event.preventDefault();
      if (key === "s") actions.current.onSaveDraft();
      else if (!completeDisabled) actions.current.onComplete();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [locked, completeDisabled]);

  return (
    <DialogFooter className="flex-col sm:flex-col">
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
      <div className="grid grid-cols-2 gap-2 sm:flex sm:items-center">
        <Button type="button" variant="outline" className="only:col-span-2 pointer-coarse:h-11" onClick={onCancel} disabled={saving}>
          {locked ? "Close" : "Cancel"}
        </Button>
        {!locked && (
          <div className="contents sm:ml-auto sm:flex sm:gap-2">
            <Button type="button" variant="secondary" className="pointer-coarse:h-11" loading={saving} onClick={onSaveDraft}>
              Save draft
            </Button>
            {completeDisabled ? (
              <>
                <Tooltip>
                  <TooltipTrigger asChild>
                    <span className="order-first col-span-2 sm:order-none inline-flex cursor-not-allowed sm:inline-block" tabIndex={0}>
                      <Button
                        type="button"
                        className="w-full pointer-coarse:h-11"
                        disabled
                      >
                        Complete consult
                      </Button>
                    </span>
                  </TooltipTrigger>
                  <TooltipContent>{completeDisabledReason}</TooltipContent>
                </Tooltip>
                {onWaiveVitals && (
                  <Button
                    type="button"
                    variant="outline"
                    className="order-first col-span-2 sm:order-none pointer-coarse:h-11 border-amber-500 text-amber-600 hover:bg-amber-50 hover:text-amber-700 dark:text-amber-400 dark:hover:bg-amber-950"
                    onClick={onWaiveVitals}
                  >
                    Complete without vitals (admin)
                  </Button>
                )}
              </>
            ) : (
              <Button type="button" className="order-first col-span-2 sm:order-none sm:px-6 pointer-coarse:h-11" loading={saving} onClick={onComplete}>
                Complete consult
              </Button>
            )}
          </div>
        )}
      </div>
    </DialogFooter>
  );
}
