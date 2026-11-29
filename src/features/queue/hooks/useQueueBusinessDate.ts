import { useState } from "react";
import { format } from "date-fns";

import { useCurrentShift } from "@/features/shifts/hooks/useShifts";

/**
 * The queue's business date. Tokens are issued on the open shift's business
 * date, which stays on yesterday after midnight until the shift is closed, so
 * the queue follows the open shift rather than the calendar. With no shift
 * open it falls back to today. Once staff pick a date themselves, it sticks.
 */
export function useQueueBusinessDate(): [string, (date: string) => void] {
  const shift = useCurrentShift();
  const [picked, setPicked] = useState<string | null>(null);
  const fallback = shift.data?.businessDate ?? format(new Date(), "yyyy-MM-dd");
  return [picked ?? fallback, setPicked];
}
