import { useState } from "react";
import { Download, X } from "lucide-react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Button } from "@/shared/components/ui/button";
import { useUpdateCheck } from "../hooks/useUpdateCheck";
import { useAppliedUpdateToast } from "../hooks/useAppliedUpdateToast";
import { UpdateDetailsDialog } from "./UpdateDetailsDialog";

/** Non-modal, dismissible for this session only — reappears on next launch. */
export function UpdateBanner() {
  const { user } = useAuth();
  const [dismissed, setDismissed] = useState(false);
  const [detailsOpen, setDetailsOpen] = useState(false);
  const { data: info } = useUpdateCheck(!!user);
  useAppliedUpdateToast(!!user);

  if (!info?.available || !info.latestVersion || dismissed) return null;

  return (
    <>
      <div className="mb-4 flex items-center gap-3 rounded-lg border bg-primary/5 px-4 py-2.5 text-sm">
        <Download className="size-4 shrink-0 text-primary" aria-hidden="true" />
        <p className="flex-1">
          Update available: v{info.latestVersion}{" "}
          <span className="text-muted-foreground">(you have v{info.currentVersion})</span>
        </p>
        <Button variant="ghost" size="sm" onClick={() => setDetailsOpen(true)}>
          Details
        </Button>
        <Button
          variant="ghost"
          size="icon-sm"
          onClick={() => setDismissed(true)}
          aria-label="Dismiss"
        >
          <X className="size-4" />
        </Button>
      </div>
      <UpdateDetailsDialog info={info} open={detailsOpen} onOpenChange={setDetailsOpen} />
    </>
  );
}
