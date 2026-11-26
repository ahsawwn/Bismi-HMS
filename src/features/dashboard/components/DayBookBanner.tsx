import { BookOpen, CheckCircle2, Clock3 } from "lucide-react";
import { Link } from "react-router-dom";

import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { Button } from "@/shared/components/ui/button";
import { formatMoney } from "@/shared/lib/utils";
import type { DayBookCard } from "../schemas/dashboardSchema";

export function DayBookBanner({ dayBook }: { dayBook: DayBookCard }) {
  const to = `/daily-records/${dayBook.businessDate}`;
  const finalized = dayBook.status === "finalized";

  return (
    <Alert className={finalized ? "border-emerald-300 bg-emerald-50 dark:border-emerald-900 dark:bg-emerald-950" : undefined}>
      {finalized ? (
        <CheckCircle2 className="size-4 text-emerald-700 dark:text-emerald-300" aria-hidden="true" />
      ) : (
        <Clock3 className="size-4" aria-hidden="true" />
      )}
      <AlertTitle>{finalized ? "Today's Day Book is finalized" : "Today's Day Book is draft"}</AlertTitle>
      <AlertDescription className="flex flex-wrap items-center gap-x-3 gap-y-2">
        <span>
          {dayBook.closingBalancePaise === null
            ? "Open the Day Book to start tracking today's cash."
            : `Closing balance ${formatMoney(dayBook.closingBalancePaise)}.`}
        </span>
        {dayBook.openShiftIds.length > 0 && (
          <span className="font-medium">
            {dayBook.openShiftIds.length} shift(s) still open.
          </span>
        )}
        <Button asChild size="sm" variant="outline">
          <Link to={to}><BookOpen /> Open Day Book</Link>
        </Button>
      </AlertDescription>
    </Alert>
  );
}
