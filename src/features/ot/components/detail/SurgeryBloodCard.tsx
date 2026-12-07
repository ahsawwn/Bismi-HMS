import { Droplet } from "lucide-react";
import { Link } from "react-router-dom";

import { componentLabel } from "@/features/bloodbank/lib/bloodbank";
import type { BloodRequest } from "@/features/bloodbank/schemas/bloodbankSchema";
import { Badge } from "@/shared/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { titleCase } from "../../lib/ot";

/** Blood requests raised for this surgery; matching and issue happen in the blood bank. */
export function SurgeryBloodCard({ requests }: { requests: BloodRequest[] }) {
  return (
    <Card>
      <CardHeader><CardTitle className="flex items-center gap-2 text-base"><Droplet className="size-4" /> Blood</CardTitle></CardHeader>
      <CardContent>
        {requests.length === 0 ? (
          <p className="text-sm text-muted-foreground">No blood was requested for this surgery.</p>
        ) : (
          <ul className="space-y-2 text-sm">
            {requests.map((request) => (
              <li key={request.id} className="flex flex-wrap items-center justify-between gap-2 rounded-md border p-2">
                <span>
                  #{request.id} · {request.unitsRequested} unit(s) {componentLabel(request.component)}
                  <span className="text-muted-foreground"> · matched {request.matchedCount}, issued {request.issuedCount}, transfused {request.transfusedCount}</span>
                </span>
                <span className="flex items-center gap-2">
                  <Badge variant="outline">{titleCase(request.status)}</Badge>
                  <Link className="text-primary underline-offset-2 hover:underline" to="/blood-bank/requests">Blood bank</Link>
                </span>
              </li>
            ))}
          </ul>
        )}
      </CardContent>
    </Card>
  );
}
