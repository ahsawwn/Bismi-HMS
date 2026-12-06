import { useState } from "react";
import { ChevronDown, ChevronRight } from "lucide-react";
import { Link } from "react-router-dom";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import {
  Table, TableBody, TableCell, TableHead, TableHeader, TableRow,
} from "@/shared/components/ui/table";
import { formatMoney } from "@/shared/lib/utils";
import { groupByVisit, isCollectable, type VisitGroup } from "../lib/billing";
import type { BillingCharge } from "../schemas/patientBillingSchema";
import { ChargeRow, type ChargeActions } from "./ChargeRow";

/** Charges grouped under their visit; visits that still owe start expanded. */
export function ChargesTable({
  charges, selected, onSelect, actions,
}: {
  charges: BillingCharge[];
  selected: Set<number>;
  onSelect: (ids: number[], checked: boolean) => void;
  actions: ChargeActions;
}) {
  const groups = groupByVisit(charges);
  // Only the user's own toggles are kept; the default follows the balance.
  const [toggled, setToggled] = useState<Record<number, boolean>>({});
  const isOpen = (group: VisitGroup) => toggled[group.visitId] ?? group.balancePaise > 0;

  return (
    <div className="overflow-x-auto rounded-md border">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead className="w-8" />
            <TableHead>Date</TableHead>
            <TableHead>Description</TableHead>
            <TableHead className="text-right">Amount</TableHead>
            <TableHead className="text-right">Paid</TableHead>
            <TableHead className="text-right">Balance</TableHead>
            <TableHead>Status</TableHead>
            <TableHead className="w-10"><span className="sr-only">Actions</span></TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {groups.map((group) => {
            const open = isOpen(group);
            const ids = group.charges.filter(isCollectable).map((charge) => charge.id);
            const picked = ids.filter((id) => selected.has(id)).length;
            return [
              <TableRow key={`visit-${group.visitId}`} className="bg-muted/40 hover:bg-muted/60">
                <TableCell className="w-8">
                  {actions.canCollect && ids.length > 0 && (
                    <Checkbox
                      checked={picked === ids.length ? true : picked > 0 ? "indeterminate" : false}
                      onCheckedChange={(checked) => onSelect(ids, checked === true)}
                      aria-label={`Select all of ${group.label}`}
                    />
                  )}
                </TableCell>
                <TableCell colSpan={4}>
                  <div className="flex flex-wrap items-center gap-2">
                    <Button
                      size="icon"
                      variant="ghost"
                      className="size-6"
                      aria-expanded={open}
                      aria-label={open ? `Collapse ${group.label}` : `Expand ${group.label}`}
                      onClick={() => setToggled((state) => ({ ...state, [group.visitId]: !open }))}
                    >
                      {open ? <ChevronDown /> : <ChevronRight />}
                    </Button>
                    <Link to={`/visits/${group.visitId}`} className="font-medium hover:underline">
                      {group.label}
                    </Link>
                    <span className="text-sm text-muted-foreground">
                      {formatDisplayDate(group.businessDate)}
                      {group.doctorName ? ` · ${group.doctorName}` : ""}
                      {` · ${group.charges.length} charge${group.charges.length === 1 ? "" : "s"}`}
                    </span>
                  </div>
                </TableCell>
                <TableCell className="text-right font-medium tabular">{formatMoney(group.balancePaise)}</TableCell>
                <TableCell colSpan={2} />
              </TableRow>,
              ...(open
                ? group.charges.map((charge) => (
                  <ChargeRow
                    key={charge.id}
                    charge={charge}
                    selected={selected.has(charge.id)}
                    onToggle={(checked) => onSelect([charge.id], checked)}
                    actions={actions}
                  />
                ))
                : []),
            ];
          })}
        </TableBody>
      </Table>
    </div>
  );
}
