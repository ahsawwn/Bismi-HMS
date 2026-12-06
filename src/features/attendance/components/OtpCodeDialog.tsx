import { Copy } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { formatClock } from "../lib/time";
import type { ShiftCloseOtp } from "../schemas/attendanceSchema";

interface OtpCodeDialogProps {
  otp: ShiftCloseOtp | null;
  staffName: string;
  onOpenChange: (open: boolean) => void;
}

/** Shows a freshly issued code once, large enough to read across a desk. */
export function OtpCodeDialog({ otp, staffName, onOpenChange }: OtpCodeDialogProps) {
  async function copy() {
    if (!otp) return;
    try {
      await navigator.clipboard.writeText(otp.code);
      toast.success("Code copied");
    } catch {
      // Plain-http LAN pages have no clipboard API; the code stays selectable.
      toast.error("Copy is not available here. Read the code out instead.");
    }
  }

  return (
    <Dialog open={otp !== null} onOpenChange={onOpenChange}>
      <DialogContent size="confirm">
        <DialogHeader>
          <DialogTitle>Shift-close code</DialogTitle>
          <DialogDescription>
            For {staffName}. Works once, and only for them.
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          {otp && (
            <div className="flex flex-col items-center gap-2 py-2">
              <output
                aria-label={`Code ${otp.code.split("").join(" ")}`}
                className="tabular select-all rounded-lg border bg-muted px-5 py-3 font-mono text-4xl font-semibold tracking-[0.3em]"
              >
                {otp.code}
              </output>
              <p className="text-sm text-muted-foreground">
                Expires at <span className="tabular">{formatClock(otp.expiresAt)}</span>
              </p>
            </div>
          )}
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" className="pointer-coarse:h-11" onClick={() => void copy()}>
            <Copy aria-hidden="true" /> Copy code
          </Button>
          <Button className="pointer-coarse:h-11" onClick={() => onOpenChange(false)}>
            Done
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
