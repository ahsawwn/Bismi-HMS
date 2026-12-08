import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { useCancelOverride } from "../../hooks/useQrAttendance";
import { formatClock } from "../../lib/time";
import { ACTION_LABELS, type OverrideRequest } from "../../schemas/qrAttendanceSchema";

/** "Waiting for an admin: Check out (asked 09:14)" with a cancel button. */
export function PendingOverrideNotice({ request }: { request: OverrideRequest }) {
  const cancel = useCancelOverride();
  return (
    <div className="flex items-center justify-between gap-3 rounded-md border bg-muted/50 p-3 text-sm">
      <p>
        Waiting for an admin: <span className="font-medium">{ACTION_LABELS[request.action]}</span>{" "}
        <span className="tabular text-muted-foreground">(asked {formatClock(request.requestedAt)})</span>
      </p>
      <Button
        type="button"
        size="sm"
        variant="outline"
        loading={cancel.isPending}
        onClick={() =>
          cancel.mutate(request.id, {
            onSuccess: () => toast.success("Request cancelled"),
            onError: (error) => toast.error(error.message),
          })
        }
      >
        Cancel request
      </Button>
    </div>
  );
}
