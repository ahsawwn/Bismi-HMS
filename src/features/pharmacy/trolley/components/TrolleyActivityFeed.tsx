import { useState } from "react";
import { Link } from "react-router-dom";
import { ChevronDown, ChevronRight } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { useTrolleyActivity } from "../hooks/useTrolley";
import { ActivitySource, activityColumns } from "./activity-columns";

/** The last 50 restocks and uses, folded away until opened. */
export function TrolleyActivityFeed() {
  const [open, setOpen] = useState(false);
  const activity = useTrolleyActivity(null, null, 50);

  return (
    <Card>
      <CardHeader className="flex flex-row items-center justify-between gap-2">
        <Button variant="ghost" size="sm" className="-ml-2" aria-expanded={open} onClick={() => setOpen(!open)}>
          {open ? <ChevronDown /> : <ChevronRight />}
          <CardTitle className="text-base">Recent activity</CardTitle>
        </Button>
        <Button asChild variant="link" size="sm">
          <Link to="/pharmacy/trolley/activity">Full activity log</Link>
        </Button>
      </CardHeader>
      {open && (
        <CardContent>
          <DataTable
            columns={activityColumns}
            data={activity.data ?? []}
            isLoading={activity.isPending}
            renderExpanded={(row) => <ActivitySource row={row} />}
          />
        </CardContent>
      )}
    </Card>
  );
}
