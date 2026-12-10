import { Link } from "react-router-dom";
import { HandCoins } from "lucide-react";

import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { formatMoney } from "@/shared/lib/utils";
import { useDayEarnings } from "../hooks/useEarnings";
import { roleLabel } from "./earnings-columns";

/** Day-book finalize: "Today's earnings: Dr. Imad Rs 2,600 · …" with a link to /earnings. */
export function DayEarningsStrip({ date }: { date: string }) {
  const day = useDayEarnings(date);
  if (day.isPending) return <Skeleton className="h-16 w-full" />;
  if (day.isError) return <p className="text-sm text-destructive">{day.error.message}</p>;
  const earning = day.data.rows.filter((row) => row.totalSharePaise > 0);
  return (
    <Alert>
      <HandCoins />
      <AlertTitle>Earnings for this day: {formatMoney(day.data.totalSharePaise)}</AlertTitle>
      <AlertDescription>
        <p className="tabular">
          {earning.length === 0
            ? "No doctor or staff shares accrued."
            : earning
                .map((row) => `${row.subjectType === "staff" ? `${roleLabel(row)} ` : ""}${row.name} ${formatMoney(row.totalSharePaise)}`)
                .join(" · ")}
        </p>
        <Link to={`/earnings?date=${date}`} className="font-medium underline underline-offset-4">
          View full breakdown
        </Link>
      </AlertDescription>
    </Alert>
  );
}
