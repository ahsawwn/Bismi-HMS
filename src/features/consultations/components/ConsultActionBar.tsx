import { Button } from "@/shared/components/ui/button";
import { DialogFooter } from "@/shared/components/ui/dialog";

/**
 * Sticky consult footer: Cancel left; Save draft (secondary) + Complete
 * consult (primary) right. Sits above the iOS home indicator and Android's
 * gesture/nav bar; buttons are 44px tall on phones for thumb taps.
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
  return (
    <DialogFooter className="flex-col gap-2 pb-[max(1rem,env(safe-area-inset-bottom))] sm:flex-col">
      {savedLabel && !locked && (
        <p className="text-right text-xs text-muted-foreground tabular" aria-live="polite">
          {savedLabel}
        </p>
      )}
      <div className="flex flex-col-reverse gap-2 sm:flex-row sm:items-center">
        <Button type="button" variant="outline" className="h-11 sm:h-9" onClick={onCancel} disabled={saving}>
          {locked ? "Close" : "Cancel"}
        </Button>
        {!locked && (
          <div className="flex flex-col-reverse gap-2 sm:ml-auto sm:flex-row">
            <Button type="button" variant="secondary" className="h-11 sm:h-9" loading={saving} onClick={onSaveDraft}>
              Save draft
            </Button>
            <Button type="button" className="h-11 sm:h-9" loading={saving} onClick={onComplete}>
              Complete consult
            </Button>
          </div>
        )}
      </div>
    </DialogFooter>
  );
}
