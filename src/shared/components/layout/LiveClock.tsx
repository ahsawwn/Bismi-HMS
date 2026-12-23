import { format } from "date-fns";

import { useNow } from "@/shared/hooks/useNow";
import { cn } from "@/shared/lib/utils";

/** Time with quiet seconds, date underneath. Size and alignment come from `className`. */
export function LiveClock({ className }: { className?: string }) {
  const now = useNow(1000);
  return (
    <time dateTime={format(now, "yyyy-MM-dd'T'HH:mm")} className={cn("tabular block text-[40px] leading-none", className)}>
      <span className="font-semibold tracking-tight">{format(now, "h:mm")}</span>
      <span className="ml-1.5 text-[0.4em] font-medium opacity-65">
        {format(now, "ss")} {format(now, "a")}
      </span>
      <span className="mt-2 block text-sm leading-5 opacity-75">{format(now, "EEEE, d MMMM yyyy")}</span>
    </time>
  );
}
