import { differenceInMinutes } from "date-fns";
import { Play } from "lucide-react";
import { toast } from "sonner";

import { formatWorked, parseUtcStamp } from "@/features/attendance/lib/time";
import { Button } from "@/shared/components/ui/button";
import { useResumeShift } from "../hooks/useShifts";

/** One tap, no dialog. Mentions the pause length when it ran past 30 minutes. */
export function ResumeShiftButton({
  shiftId, pausedAt, size = "sm",
}: {
  shiftId: number;
  pausedAt: string | null;
  size?: "sm" | "default";
}) {
  const resume = useResumeShift();
  return (
    <Button
      size={size}
      loading={resume.isPending}
      onClick={() =>
        resume.mutate(shiftId, {
          onSuccess: () => {
            const minutes = pausedAt ? differenceInMinutes(new Date(), parseUtcStamp(pausedAt)) : 0;
            toast.success(minutes > 30 ? `Resumed — paused for ${formatWorked(minutes)}` : "Shift resumed");
          },
          onError: (error) => toast.error(error.message),
        })
      }
    >
      <Play /> Resume
    </Button>
  );
}
