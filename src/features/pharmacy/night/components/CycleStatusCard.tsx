import { useState } from "react";
import { Moon, Sun, TriangleAlert } from "lucide-react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn, formatMoney } from "@/shared/lib/utils";
import type { CycleAction } from "../api/nightApi";
import { useNightStatus } from "../hooks/useNight";
import { isPast, timeOf, TONE, untilText } from "../lib/night-format";
import { CycleActionDialog } from "./CycleActionDialog";

/** Top of /pharmacy/night: is a cycle open, and what can be done about it now. */
export function CycleStatusCard() {
  const status = useNightStatus();
  const isAdmin = useAuth().user?.role === "admin";
  const [action, setAction] = useState<CycleAction | null>(null);
  if (status.isPending) return <Skeleton className="h-28" />;
  if (status.isError) return <p className="text-sm text-destructive">{status.error.message}</p>;
  const s = status.data;
  const cycle = s.cycle;
  const overdue = cycle !== null && isPast(s.now, s.nextCloseAt);

  let tone: keyof typeof TONE = "muted";
  let Icon = Sun;
  let title: string;
  let detail: string;
  const buttons: { action: CycleAction; label: string; disabled?: boolean; destructive?: boolean }[] = [];

  if (cycle) {
    tone = overdue ? "bad" : cycle.openedForced && !s.inNightWindow ? "warn" : "good";
    Icon = overdue ? TriangleAlert : Moon;
    title = `Night cycle open · opened ${timeOf(cycle.openedAt)}${cycle.openedForced ? " (forced)" : ""}`;
    detail = `Restocked ${cycle.restockedItems} item${cycle.restockedItems === 1 ? "" : "s"} · dispensed ${formatMoney(cycle.totalDispensedPaise)}`;
    if (overdue) detail += ` · auto-close was due ${timeOf(s.nextCloseAt)} — close it now`;
    else if (s.nextCloseAt) detail += ` · ${s.autoCloseEnabled ? "auto-closes" : "closes"} at ${timeOf(s.nextCloseAt)} (${untilText(s.now, s.nextCloseAt)})`;
    buttons.push({ action: "close", label: "Close cycle", disabled: !s.canCloseNow && !overdue });
    if (isAdmin && !s.canCloseNow && !overdue) buttons.push({ action: "force_close", label: "Force close", destructive: true });
  } else if (s.autoOpenMissed) {
    tone = "bad";
    Icon = TriangleAlert;
    title = "No cycle open — auto-open may have failed";
    detail = s.autoOpenEnabled
      ? `The night cycle should have opened at ${s.openTime}. Check the main pharmacy stock and open it now.`
      : `Auto-open is off. Open the night cycle to move stock from the main pharmacy.`;
    buttons.push({ action: "open", label: "Open cycle", disabled: !s.canOpenNow });
    if (isAdmin && !s.canOpenNow) buttons.push({ action: "force_open", label: "Open cycle now", destructive: true });
  } else {
    title = s.lastClosed?.closedAt
      ? `Night cycle closed · last closed ${timeOf(s.lastClosed.closedAt)} on ${s.lastClosed.closedAt.slice(0, 10)}`
      : "Night cycle closed";
    detail = s.ranTonight
      ? "Tonight's cycle has already run."
      : `${s.autoOpenEnabled ? "Opens automatically" : "Open it"} at ${s.openTime} (${untilText(s.now, s.nextOpenAt)}).`;
    if (s.canOpenNow && !s.ranTonight) buttons.push({ action: "open", label: "Open cycle" });
    if (isAdmin) buttons.push({ action: "force_open", label: "Force open", destructive: true });
  }

  return (
    <Card className={cn(TONE[tone])}>
      <CardContent className="flex flex-wrap items-start justify-between gap-4">
        <div className="flex items-start gap-3">
          <Icon className="mt-0.5 size-5" aria-hidden="true" />
          <div className="space-y-1">
            <p className="font-semibold">{title}</p>
            <p className="tabular text-sm">{detail}</p>
            <p className="text-xs text-muted-foreground">
              Night hours {s.openTime}–{s.closeTime}. Dispensing needs an open cycle while the main pharmacy is closed.
            </p>
          </div>
        </div>
        <div className="flex flex-wrap gap-2">
          {buttons.map((button) => (
            <Button
              key={button.action}
              size="sm"
              variant={button.destructive ? "outline" : "default"}
              disabled={button.disabled}
              title={button.disabled ? "Only within 30 minutes of the scheduled time" : undefined}
              onClick={() => setAction(button.action)}
            >
              {button.label}
            </Button>
          ))}
        </div>
      </CardContent>
      {action && <CycleActionDialog action={action} onClose={() => setAction(null)} />}
    </Card>
  );
}
