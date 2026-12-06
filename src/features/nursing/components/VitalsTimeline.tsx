import { format } from "date-fns";

import { Badge } from "@/shared/components/ui/badge";
import { cn } from "@/shared/lib/utils";
import { readingsOf } from "../lib/vitalsFlags";
import { parseUtc, type Vitals } from "../schemas/nursingSchema";

/** Newest first; out-of-range readings are shown in the destructive colour. */
export function VitalsTimeline({ vitals }: { vitals: Vitals[] }) {
  return (
    <ol className="space-y-3">
      {vitals.map((entry) => (
        <li key={entry.id} className="rounded-md border p-3">
          <div className="flex flex-wrap items-baseline justify-between gap-2 text-sm">
            <span className="font-medium tabular">{format(parseUtc(entry.recordedAt), "dd MMM yyyy, h:mm a")}</span>
            <span className="text-muted-foreground">{entry.recordedByName}</span>
          </div>
          <div className="mt-2 flex flex-wrap gap-1.5">
            {readingsOf(entry).map((reading) => (
              <Badge
                key={reading.label}
                variant="outline"
                className={cn("tabular", reading.abnormal && "border-destructive text-destructive")}
              >
                {reading.label} {reading.value}
              </Badge>
            ))}
          </div>
          {entry.notes && <p className="mt-2 text-sm text-muted-foreground">{entry.notes}</p>}
        </li>
      ))}
    </ol>
  );
}
