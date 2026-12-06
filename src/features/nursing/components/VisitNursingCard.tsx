import { useState } from "react";
import { Activity, BedDouble } from "lucide-react";

import { useAdmissions } from "@/features/ipd/hooks/useIpd";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { AdmissionNursingDialog } from "./AdmissionNursingDialog";

/** On a visit that became an indoor stay: where the patient is and the nursing record. */
export function VisitNursingCard({ visitId }: { visitId: number }) {
  const admissions = useAdmissions();
  const [open, setOpen] = useState(false);
  const stays = (admissions.data ?? []).filter((admission) => admission.visitId === visitId);
  // Newest row of the stay (a bed transfer opens a new admission row).
  const current = stays.sort((a, b) => b.id - a.id)[0];
  if (!current) return null;

  return (
    <Card>
      <CardContent className="flex flex-wrap items-center justify-between gap-3 pt-6">
        <div className="flex items-center gap-2">
          <BedDouble className="h-5 w-5 text-muted-foreground" />
          <div>
            <h3 className="text-sm font-medium">Indoor stay</h3>
            <p className="text-sm text-muted-foreground">
              {current.wardName} · bed {current.bedNumber} · {current.status}
            </p>
          </div>
        </div>
        <Button variant="outline" size="sm" onClick={() => setOpen(true)}>
          <Activity /> Vitals & nursing notes
        </Button>
      </CardContent>
      {open && <AdmissionNursingDialog admission={current} onClose={() => setOpen(false)} />}
    </Card>
  );
}
