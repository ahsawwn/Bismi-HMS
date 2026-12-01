import { useNavigate } from "react-router-dom";

import type { OpenVisit } from "@/features/patients/schemas/patientHistorySchema";
import { Button } from "@/shared/components/ui/button";

/** A visit is already open today: open it, or say a second one is meant. */
export function OpenVisitNotice({
  visit,
  confirmed,
  onCreateAnother,
  onLeave,
}: {
  visit: OpenVisit;
  confirmed: boolean;
  onCreateAnother: () => void;
  onLeave: () => void;
}) {
  const navigate = useNavigate();
  const token = visit.tokenLabel ?? `visit #${visit.visitId}`;
  const which = visit.doctorName ? `${token} with ${visit.doctorName}` : token;
  if (confirmed) {
    return (
      <p className="text-sm text-muted-foreground">
        A second visit will be created; {which} stays open.
      </p>
    );
  }
  return (
    <div role="alert" className="space-y-2 rounded-lg border border-primary/40 bg-primary/5 p-3">
      <p className="text-sm font-medium">
        This patient already has an open visit ({which}). Open it or create a new visit?
      </p>
      <div className="flex flex-wrap gap-2">
        <Button
          type="button"
          size="sm"
          onClick={() => {
            onLeave();
            navigate(`/visits/${visit.visitId}`);
          }}
        >
          Open visit
        </Button>
        <Button type="button" size="sm" variant="outline" onClick={onCreateAnother}>
          Create a new visit
        </Button>
      </div>
    </div>
  );
}
