import { useState } from "react";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { CRITICAL_CAPABILITY_WORKFLOW } from "../lib/capabilityLabels";
import type { CriticalRemovalDetail } from "../schemas/roleSchema";

interface CriticalCapabilityConfirmDialogProps {
  detail: CriticalRemovalDetail | null;
  busy?: boolean;
  onCancel: () => void;
  onConfirm: () => void;
}

const CONFIRM_WORD = "REMOVE";

export function CriticalCapabilityConfirmDialog({
  detail,
  busy = false,
  onCancel,
  onConfirm,
}: CriticalCapabilityConfirmDialogProps) {
  const [typed, setTyped] = useState("");
  const confirmed = typed.trim() === CONFIRM_WORD;

  return (
    <Dialog
      open={detail !== null}
      onOpenChange={(open) => {
        if (!open) {
          setTyped("");
          onCancel();
        }
      }}
    >
      <DialogContent size="confirm">
        <DialogHeader>
          <DialogTitle>Remove critical capability?</DialogTitle>
        </DialogHeader>
        <DialogBody>
          {detail && (
            <>
              <p className="text-sm">
                You&apos;re about to remove{" "}
                <strong>&quot;{detail.capabilityLabels.join(", ")}&quot;</strong> from the{" "}
                <strong>&quot;{detail.roleLabel}&quot;</strong> role.
              </p>
              <p className="text-sm text-destructive">
                This will break:{" "}
                {detail.capabilities
                  .map((capability) => CRITICAL_CAPABILITY_WORKFLOW[capability])
                  .filter(Boolean)
                  .join(" ")}
              </p>
              <p className="text-sm text-muted-foreground">
                Affected users: {detail.affectedUserCount} active user
                {detail.affectedUserCount === 1 ? "" : "s"} with role &quot;{detail.roleLabel}&quot;
              </p>
              <div className="space-y-1.5">
                <Label htmlFor="critical-confirm-word">
                  Type &quot;{CONFIRM_WORD}&quot; to confirm
                </Label>
                <Input
                  id="critical-confirm-word"
                  autoComplete="off"
                  value={typed}
                  onChange={(event) => setTyped(event.target.value)}
                  placeholder={CONFIRM_WORD}
                />
              </div>
            </>
          )}
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={onCancel}>
            Cancel
          </Button>
          <Button
            type="button"
            variant="destructive"
            disabled={!confirmed}
            loading={busy}
            onClick={onConfirm}
          >
            Remove capability
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
