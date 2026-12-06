import { useState } from "react";
import { Plus } from "lucide-react";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { Button } from "@/shared/components/ui/button";
import { DatePicker } from "@/shared/components/ui/date-picker";
import type { RowContextAction } from "@/shared/components/ui/row-context-menu";
import { useBloodAccess } from "../hooks/useBloodAccess";
import { useBloodSettings, useBloodUnits, useDiscardUnit, useReturnUnit } from "../hooks/useBloodBank";
import { componentLabel, label } from "../lib/bloodbank";
import { BLOOD_GROUPS, COMPONENTS, type BloodUnit } from "../schemas/bloodbankSchema";
import { ReasonDialog } from "./ReasonDialog";
import { ReceiveUnitsDialog } from "./ReceiveUnitsDialog";
import { unitColumns } from "./unit-columns";

const STATUSES = ["available", "reserved", "crossmatched", "issued", "transfused", "expired", "discarded", "returned"];
const FILTERS = [
  { columnId: "bloodGroup", title: "Group", options: BLOOD_GROUPS.map((g) => ({ value: g, label: g })) },
  { columnId: "component", title: "Component", options: COMPONENTS.map((c) => ({ value: c, label: componentLabel(c) })) },
  { columnId: "status", title: "Status", options: STATUSES.map((s) => ({ value: s, label: label(s) })) },
];
const OUT_OF = ["available", "reserved", "expired"];

export function InventoryTab() {
  const access = useBloodAccess();
  const { canViewBilling } = usePermissions();
  const [expiryFrom, setExpiryFrom] = useState<string | null>(null);
  const [expiryTo, setExpiryTo] = useState<string | null>(null);
  const units = useBloodUnits({ expiryFrom, expiryTo });
  const settings = useBloodSettings();
  const discard = useDiscardUnit();
  const giveBack = useReturnUnit();
  const [receiving, setReceiving] = useState(false);
  const [moving, setMoving] = useState<{ unit: BloodUnit; kind: "discard" | "return" } | null>(null);

  const actions = (unit: BloodUnit): RowContextAction[] =>
    access.canLab && OUT_OF.includes(unit.status)
      ? [
          { label: "Return to source bank", onSelect: () => setMoving({ unit, kind: "return" }) },
          { label: "Discard", destructive: true, onSelect: () => setMoving({ unit, kind: "discard" }) },
        ]
      : [];
  const mutation = moving?.kind === "discard" ? discard : giveBack;

  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center justify-end gap-2">
        <span className="text-sm text-muted-foreground">Expiry between</span>
        <DatePicker value={expiryFrom} onChange={setExpiryFrom} placeholder="From" clearable className="w-40" />
        <DatePicker value={expiryTo} onChange={setExpiryTo} placeholder="To" clearable className="w-40" />
        {access.canLab && <Button size="sm" onClick={() => setReceiving(true)}><Plus /> Receive units</Button>}
      </div>
      <DataTable
        columns={unitColumns(actions, settings.data?.expiryWarningDays ?? 7, canViewBilling)}
        data={units.data ?? []}
        isLoading={units.isPending}
        searchKey="bagNumber"
        searchPlaceholder="Search bag number…"
        facetedFilters={FILTERS}
        rowActions={actions}
        csv={{
          filename: "blood-units",
          header: ["Bag", "Group", "Component", "Expiry", "Status", "Source"],
          row: (u) => [u.bagNumber, u.bloodGroup, componentLabel(u.component), u.expiryOn, u.status, u.sourceBloodBank ?? ""],
        }}
      />
      {units.isError && <p className="text-sm text-destructive">{units.error.message}</p>}
      {receiving && <ReceiveUnitsDialog onClose={() => setReceiving(false)} />}
      {moving && (
        <ReasonDialog
          title={`${moving.kind === "discard" ? "Discard" : "Return"} bag ${moving.unit.bagNumber}`}
          description={moving.kind === "discard"
            ? "The unit leaves stock for good (expired, damaged, failed inspection)."
            : "The unit goes back to the bank it came from."}
          actionLabel={moving.kind === "discard" ? "Discard unit" : "Return unit"}
          mutation={mutation}
          onSubmit={(reason) => mutation.mutateAsync({ unitId: moving.unit.id, reason })}
          onClose={() => setMoving(null)}
        />
      )}
    </div>
  );
}
