import { useState } from "react";
import { toast } from "sonner";

import { DataTable } from "@/shared/components/data-table/DataTable";
import type { RowContextAction } from "@/shared/components/ui/row-context-menu";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { openCrossmatchReport, printIssueSlip } from "../api/bloodbankPrint";
import { useBloodAccess } from "../hooks/useBloodAccess";
import { useBloodRequests, useCancelRequest } from "../hooks/useBloodBank";
import { label } from "../lib/bloodbank";
import type { BloodRequest } from "../schemas/bloodbankSchema";
import { IssueUnitsDialog } from "./IssueUnitsDialog";
import { MatchUnitsDialog } from "./MatchUnitsDialog";
import { ReasonDialog } from "./ReasonDialog";
import { RequestCrossMatches } from "./RequestCrossMatches";
import { requestColumns } from "./request-columns";

const STATUSES = ["all", "pending", "matched", "issued", "partially_transfused", "transfused", "cancelled"];
const OPEN = ["pending", "matched", "issued", "partially_transfused"];

function run(task: Promise<void>) {
  task.catch((error: Error) => toast.error(error.message));
}

export function RequestsTab() {
  const access = useBloodAccess();
  const [status, setStatus] = useState("all");
  const requests = useBloodRequests(status === "all" ? null : status);
  const cancel = useCancelRequest();
  const [matching, setMatching] = useState<BloodRequest | null>(null);
  const [issuing, setIssuing] = useState<BloodRequest | null>(null);
  const [cancelling, setCancelling] = useState<BloodRequest | null>(null);

  const actions = (row: BloodRequest): RowContextAction[] => {
    const open = OPEN.includes(row.status);
    const list: RowContextAction[] = [];
    if (access.canLab && open && row.matchedCount < row.unitsRequested) {
      list.push({ label: "Match units", onSelect: () => setMatching(row) });
    }
    if (access.canLab && open && row.matchedCount > row.issuedCount) {
      list.push({ label: "Issue units", onSelect: () => setIssuing(row) });
    }
    if (row.matchedCount > 0 || row.issuedCount > 0) {
      list.push({ label: "Cross-match report (A4)", onSelect: () => run(openCrossmatchReport(row.id)) });
    }
    if (row.issuedCount > 0) {
      list.push({ label: "Print issue slip (80mm)", onSelect: () => run(printIssueSlip(row.id)) });
    }
    if (access.canCancel && open && row.transfusedCount === 0) {
      list.push({ label: "Cancel request", destructive: true, separatorBefore: true, onSelect: () => setCancelling(row) });
    }
    return list;
  };

  return (
    <div className="space-y-3">
      <div className="flex justify-end">
        <Select value={status} onValueChange={setStatus}>
          <SelectTrigger className="h-9 w-52" aria-label="Request status"><SelectValue /></SelectTrigger>
          <SelectContent>
            {STATUSES.map((value) => (
              <SelectItem key={value} value={value} className="capitalize">{value === "all" ? "All requests" : label(value)}</SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
      <DataTable
        columns={requestColumns(actions)}
        data={requests.data ?? []}
        isLoading={requests.isPending}
        searchKey="patientName"
        searchPlaceholder="Search patient…"
        rowActions={actions}
        renderExpanded={(row) => <RequestCrossMatches request={row} />}
      />
      {requests.isError && <p className="text-sm text-destructive">{requests.error.message}</p>}
      {matching && <MatchUnitsDialog request={matching} onClose={() => setMatching(null)} />}
      {issuing && <IssueUnitsDialog request={issuing} onClose={() => setIssuing(null)} />}
      {cancelling && (
        <ReasonDialog
          title={`Cancel request for ${cancelling.patientName}`}
          description="Cross-matched units go back to stock. Issued units cannot return to stock and are recorded as discarded."
          actionLabel="Cancel request"
          mutation={cancel}
          onSubmit={(reason) => cancel.mutateAsync({ requestId: cancelling.id, reason })}
          onClose={() => setCancelling(null)}
        />
      )}
    </div>
  );
}
