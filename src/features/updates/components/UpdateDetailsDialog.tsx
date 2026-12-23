import { useState } from "react";
import { AlertTriangle, Download, RotateCw } from "lucide-react";

import { RequirePermission } from "@/features/permissions/components/RequirePermission";
import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Label } from "@/shared/components/ui/label";
import { useApplyUpdate } from "../hooks/useApplyUpdate";
import type { UpdateInfo } from "../schemas/updateSchema";

const WARNING =
  "Updating restarts Bismi. Everyone using the phones will be briefly disconnected (~30 seconds). Do this after closing time — not during OPD.";

function formatMb(bytes: number): string {
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function UpdateDetailsDialog({
  info,
  open,
  onOpenChange,
}: {
  info: UpdateInfo;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const [confirming, setConfirming] = useState(false);
  const [acknowledged, setAcknowledged] = useState(false);
  const apply = useApplyUpdate();

  const busy = apply.phase === "downloading" || apply.phase === "installing";

  const close = (next: boolean) => {
    if (busy) return;
    if (!next) {
      setConfirming(false);
      setAcknowledged(false);
      apply.reset();
    }
    onOpenChange(next);
  };

  return (
    <Dialog open={open} onOpenChange={close}>
      <DialogContent size="confirm">
        <DialogHeader>
          <DialogTitle>Update available</DialogTitle>
          <DialogDescription>
            v{info.latestVersion} is available (you have v{info.currentVersion})
            {info.pubDate ? ` · released ${new Date(info.pubDate).toLocaleDateString()}` : ""}
          </DialogDescription>
        </DialogHeader>
        <DialogBody className="space-y-4">
          {info.notes && (
            <div className="rounded-md border bg-muted/30 p-3 text-sm whitespace-pre-wrap">{info.notes}</div>
          )}

          {apply.phase === "error" && (
            <Alert variant="destructive">
              <AlertTriangle />
              <AlertTitle>Update failed</AlertTitle>
              <AlertDescription>
                {apply.error ?? "Something went wrong."} Your current version is still working.
              </AlertDescription>
            </Alert>
          )}

          {apply.phase === "downloading" && (
            <div className="space-y-2">
              <p className="text-sm text-muted-foreground">
                Downloading update…
                {apply.progress &&
                  ` ${formatMb(apply.progress.downloaded)}${
                    apply.progress.total ? ` / ${formatMb(apply.progress.total)}` : ""
                  }`}
              </p>
              <div className="h-2 w-full overflow-hidden rounded-full bg-muted">
                <div
                  className="h-full rounded-full bg-primary transition-all"
                  style={{
                    width:
                      apply.progress?.total && apply.progress.total > 0
                        ? `${Math.min(100, (apply.progress.downloaded / apply.progress.total) * 100)}%`
                        : "15%",
                  }}
                />
              </div>
            </div>
          )}

          {apply.phase === "installing" && (
            <p className="text-sm font-medium">Installing — Bismi will restart in a moment…</p>
          )}

          {!busy && apply.phase !== "error" && (
            <Alert variant="warning">
              <AlertTriangle />
              <AlertTitle>Before you update</AlertTitle>
              <AlertDescription>{WARNING}</AlertDescription>
            </Alert>
          )}

          {confirming && !busy && (
            <div className="flex items-start gap-2">
              <Checkbox
                id="update-ack"
                checked={acknowledged}
                onCheckedChange={(checked) => setAcknowledged(checked === true)}
              />
              <Label htmlFor="update-ack" className="font-normal leading-snug">
                I understand the system will restart and phones will briefly disconnect
              </Label>
            </div>
          )}
        </DialogBody>
        <DialogFooter>
          {apply.phase === "error" ? (
            <>
              <Button variant="outline" onClick={() => close(false)}>Close</Button>
              <Button onClick={() => { apply.reset(); setConfirming(true); }}>
                <RotateCw /> Retry
              </Button>
            </>
          ) : busy ? null : confirming ? (
            <>
              <Button variant="outline" onClick={() => setConfirming(false)}>Back</Button>
              <RequirePermission permission="manage_settings" action="update the app">
                <Button onClick={() => void apply.run()} disabled={!acknowledged}>
                  <Download /> Update now
                </Button>
              </RequirePermission>
            </>
          ) : (
            <>
              <Button variant="outline" onClick={() => close(false)}>Remind me later</Button>
              <RequirePermission permission="manage_settings" action="update the app">
                <Button onClick={() => setConfirming(true)}>
                  <Download /> Update now
                </Button>
              </RequirePermission>
            </>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
