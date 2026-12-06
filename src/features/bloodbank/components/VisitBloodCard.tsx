import { useState } from "react";
import { Droplet, Plus } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useBloodAccess } from "../hooks/useBloodAccess";
import { useBloodSettings, useVisitBlood } from "../hooks/useBloodBank";
import { BloodHistory } from "./BloodHistory";
import { BloodRequestDialog } from "./BloodRequestDialog";

/** Visit detail "Blood": requests, cross-matches and transfusions for this visit. */
export function VisitBloodCard({ visitId, open: visitOpen }: { visitId: number; open: boolean }) {
  const access = useBloodAccess();
  const settings = useBloodSettings();
  const blood = useVisitBlood(visitId);
  const [requesting, setRequesting] = useState(false);
  const hasAny = (blood.data?.requests.length ?? 0) > 0;
  const canRequest = access.canRequest && visitOpen && settings.data?.enabled !== false;
  if (!hasAny && !canRequest) return null;

  return (
    <Card>
      <CardHeader className="flex flex-row items-center justify-between gap-2 space-y-0">
        <CardTitle className="flex items-center gap-2 text-base"><Droplet className="size-4" /> Blood</CardTitle>
        {canRequest && (
          <Button size="sm" variant="outline" onClick={() => setRequesting(true)}><Plus /> Request blood</Button>
        )}
      </CardHeader>
      <CardContent>
        {blood.isPending && <Skeleton className="h-12 w-full" />}
        {blood.isError && <p className="text-sm text-destructive">{blood.error.message}</p>}
        {blood.data && <BloodHistory blood={blood.data} />}
      </CardContent>
      {requesting && <BloodRequestDialog visitId={visitId} onClose={() => setRequesting(false)} />}
    </Card>
  );
}
