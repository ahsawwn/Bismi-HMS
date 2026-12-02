import { Link } from "react-router-dom";
import { CircleCheck, Siren, TriangleAlert } from "lucide-react";

import { Card, CardContent } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import { useTrolleyStatus } from "../hooks/useTrolley";

const TONE = {
  bad: "border-destructive/50 bg-destructive/10 text-destructive",
  warn: "border-amber-500/50 bg-amber-500/10 text-amber-700 dark:text-amber-300",
  good: "border-emerald-500/50 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300",
};

/** Owner dashboard card: red when items are low, amber when batches expire soon, green otherwise. */
export function TrolleyStatusCard() {
  const status = useTrolleyStatus();
  if (status.isPending) return <Skeleton className="h-20" />;
  if (status.isError) return <p className="text-sm text-destructive">Trolley status: {status.error.message}</p>;
  const s = status.data;
  const items = (n: number) => `${n} item${n === 1 ? "" : "s"}`;
  const batches = (n: number) => `${n} batch${n === 1 ? "" : "es"}`;

  let tone: keyof typeof TONE = "good";
  let Icon = CircleCheck;
  const lines: string[] = [];
  if (s.lowCount > 0) {
    tone = "bad";
    Icon = Siren;
    lines.push(`${items(s.lowCount)} low stock`);
  }
  if (s.expiredCount > 0) {
    tone = "bad";
    Icon = Siren;
    lines.push(`${batches(s.expiredCount)} expired — dispose`);
  }
  if (s.criticalCount > 0 || s.expiringCount > 0) {
    if (tone === "good") {
      tone = "warn";
      Icon = TriangleAlert;
    }
    lines.push(s.criticalCount > 0
      ? `${batches(s.criticalCount)} expiring within ${s.criticalDays} days`
      : `${batches(s.expiringCount)} expiring within ${s.warningDays} days`);
  }
  if (s.itemCount === 0) lines.push("No trolley items set up yet");
  else if (lines.length === 0) lines.push("Trolley stocked");

  return (
    <Link to="/pharmacy/trolley" className="block rounded-xl focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none">
      <Card className={cn("transition-colors hover:brightness-95", TONE[tone])}>
        <CardContent className="flex items-start gap-3">
          <Icon className="mt-0.5 size-5" />
          <div>
            <p className="text-sm font-medium">Emergency trolley status</p>
            {lines.map((line) => <p key={line} className="tabular text-lg font-semibold">{line}</p>)}
          </div>
        </CardContent>
      </Card>
    </Link>
  );
}
