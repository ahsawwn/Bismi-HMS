import { useState } from "react";
import { ChevronRight, Wallet } from "lucide-react";
import { Link } from "react-router-dom";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { Button } from "@/shared/components/ui/button";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { toIsoDate } from "@/shared/components/ui/date-picker";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn, formatMoney } from "@/shared/lib/utils";
import { useOutstandingPatients } from "../hooks/usePatientBilling";
import { daysSince, outstandingTone } from "../lib/billing";

/**
 * Reception's "Outstanding today": patients who left today's visits owing
 * money (or, switched, everyone who owes). Each row opens that patient's billing.
 */
export function OutstandingPatientsCard({ businessDate }: { businessDate?: string }) {
  const { canViewBilling } = usePermissions();
  const [everyone, setEveryone] = useState(false);
  const [open, setOpen] = useState(false);
  const since = everyone ? null : (businessDate ?? toIsoDate(new Date()));
  const patients = useOutstandingPatients(since, canViewBilling);
  if (!canViewBilling) return null;
  const rows = patients.data ?? [];
  const total = rows.reduce((sum, row) => sum + row.outstandingPaise, 0);

  return (
    <Card className="gap-3 py-4">
      <CardHeader className="px-4">
        <CardTitle className="flex items-center gap-2 text-sm font-medium">
          <Wallet className="size-4 text-muted-foreground" aria-hidden="true" />
          {everyone ? "All outstanding" : "Outstanding today"}
          {patients.isPending ? <Skeleton className="h-4 w-24" /> : (
            <span className={cn("tabular", outstandingTone(total))}>
              {formatMoney(total)} · {rows.length} patient{rows.length === 1 ? "" : "s"}
            </span>
          )}
        </CardTitle>
        <CardAction className="flex gap-1">
          <Button size="xs" variant="ghost" onClick={() => setEveryone(!everyone)}>
            {everyone ? "Today only" : "Show all"}
          </Button>
          <Button size="xs" variant="outline" onClick={() => setOpen(!open)} aria-expanded={open}>
            {open ? "Hide" : "Show list"}
          </Button>
        </CardAction>
      </CardHeader>
      {open && (
        <CardContent className="px-4">
          {patients.isError ? (
            <p className="text-sm text-destructive">{patients.error.message}</p>
          ) : rows.length === 0 ? (
            <p className="text-sm text-muted-foreground">Nobody owes money.</p>
          ) : (
            <ul className="divide-y rounded-md border">
              {rows.map((row) => (
                <li key={row.patientId}>
                  <Link
                    to={`/patients/${row.patientId}/billing`}
                    className="flex items-center gap-3 px-3 py-2 text-sm hover:bg-muted/50"
                  >
                    <span className="min-w-0 flex-1">
                      <span className="font-medium">{row.name}</span>
                      <span className="ml-2 text-xs text-muted-foreground">
                        {row.phone ?? `#${row.patientId}`} · {row.chargeCount} charge{row.chargeCount === 1 ? "" : "s"}
                        {` · oldest ${daysSince(row.oldestUnpaidDate)} days`}
                      </span>
                    </span>
                    <span className={cn("font-medium tabular", outstandingTone(row.outstandingPaise))}>
                      {formatMoney(row.outstandingPaise)}
                    </span>
                    <ChevronRight className="size-4 text-muted-foreground" aria-hidden="true" />
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </CardContent>
      )}
    </Card>
  );
}
