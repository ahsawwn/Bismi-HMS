import { useState } from "react";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";

/**
 * Form-dialog close guard. Spread `contentProps` on `DialogContent`: overlay
 * clicks never close the form, and Esc / Cancel / ✕ ask "Unsaved changes?"
 * when `dirty`. Pass `requestClose` to the Dialog's `onOpenChange(false)` path
 * and render `confirm` once next to the dialog.
 */
export function useGuardedClose(dirty: boolean, close: () => void) {
  const [asking, setAsking] = useState(false);

  function requestClose() {
    if (dirty) setAsking(true);
    else close();
  }

  const contentProps = {
    onInteractOutside: (event: Event) => event.preventDefault(),
    onEscapeKeyDown: (event: KeyboardEvent) => {
      event.preventDefault();
      requestClose();
    },
  };

  const confirm = (
    <AlertDialog open={asking} onOpenChange={setAsking}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Unsaved changes?</AlertDialogTitle>
          <AlertDialogDescription>
            You have changes that are not saved. Close anyway and discard them?
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Keep editing</AlertDialogCancel>
          <AlertDialogAction
            onClick={() => {
              setAsking(false);
              close();
            }}
          >
            Discard
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );

  return { requestClose, contentProps, confirm };
}
