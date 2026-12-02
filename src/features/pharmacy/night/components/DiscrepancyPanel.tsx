import { CircleCheck, TriangleAlert } from "lucide-react";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useNightDiscrepancies } from "../hooks/useNight";
import { DiscrepancyTable } from "./DiscrepancyTable";

/** The safety net: every item line in the range whose units do not add up. */
export function DiscrepancyPanel({ from, to }: { from: string; to: string }) {
  const lines = useNightDiscrepancies(from, to);
  const gaps = (lines.data ?? []).filter((line) => line.gap !== 0);

  return (
    <Card>
      <CardHeader>
        <CardTitle className="flex items-center gap-2">
          {gaps.length === 0
            ? <CircleCheck className="size-4 text-muted-foreground" aria-hidden="true" />
            : <TriangleAlert className="size-4 text-destructive" aria-hidden="true" />}
          Discrepancies
        </CardTitle>
        <CardDescription>
          Expected return = received − dispensed − discarded. Any unit not returned or still on hand is a gap.
        </CardDescription>
      </CardHeader>
      <CardContent>
        {lines.isPending && <Skeleton className="h-16" />}
        {lines.isError && <p className="text-sm text-destructive">{lines.error.message}</p>}
        {lines.data && gaps.length === 0 && (
          <p className="text-sm text-muted-foreground">
            No gaps in {lines.data.length} item line{lines.data.length === 1 ? "" : "s"} for this period.
          </p>
        )}
        {gaps.length > 0 && <DiscrepancyTable lines={gaps} />}
      </CardContent>
    </Card>
  );
}
