import { Ban, Eye, HandCoins, MoreHorizontal } from "lucide-react";
import { useNavigate } from "react-router-dom";

import { ChargeStatusBadge } from "@/features/payments/components/ChargeBalance";
import { deniedMessage } from "@/features/permissions/components/RequirePermission";
import { usePermission } from "@/features/permissions/hooks/usePermission";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import {
  DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import { TableCell, TableRow } from "@/shared/components/ui/table";
import { cn, formatMoney } from "@/shared/lib/utils";
import { isCollectable } from "../lib/billing";
import type { BillingCharge } from "../schemas/patientBillingSchema";

export type ChargeActions = {
  canCollect: boolean;
  onCollect: (charge: BillingCharge) => void;
  onVoid: (charge: BillingCharge) => void;
};

/** One charge under its visit: selectable while it still owes money. */
export function ChargeRow({
  charge, selected, onToggle, actions,
}: {
  charge: BillingCharge;
  selected: boolean;
  onToggle: (checked: boolean) => void;
  actions: ChargeActions;
}) {
  const canVoid = usePermission("void_charge").allowed;
  const navigate = useNavigate();
  const voided = charge.status === "voided";
  const collectable = isCollectable(charge);
  const money = cn("text-right tabular", voided && "line-through text-muted-foreground");
  return (
    <TableRow data-state={selected ? "selected" : undefined}>
      <TableCell className="w-8">
        {actions.canCollect && collectable && (
          <Checkbox
            checked={selected}
            onCheckedChange={(checked) => onToggle(checked === true)}
            aria-label={`Select ${charge.description}`}
          />
        )}
      </TableCell>
      <TableCell className="whitespace-nowrap">{formatDisplayDate(charge.businessDate)}</TableCell>
      <TableCell className={cn(voided && "line-through text-muted-foreground")}>
        {charge.description}
        {charge.voidedReason && (
          <span className="block text-xs text-muted-foreground no-underline">Voided: {charge.voidedReason}</span>
        )}
      </TableCell>
      <TableCell className={money}>{formatMoney(charge.amountPaise)}</TableCell>
      <TableCell className={money}>{formatMoney(charge.paidPaise)}</TableCell>
      <TableCell className={money}>{formatMoney(voided ? 0 : charge.balancePaise)}</TableCell>
      <TableCell><ChargeStatusBadge status={charge.status} /></TableCell>
      <TableCell className="w-10 text-right">
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button size="icon" variant="ghost" aria-label={`Actions for ${charge.description}`}>
              <MoreHorizontal />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            {actions.canCollect && collectable && (
              <DropdownMenuItem onSelect={() => actions.onCollect(charge)}>
                <HandCoins /> Collect
              </DropdownMenuItem>
            )}
            <DropdownMenuItem onSelect={() => void navigate(`/visits/${charge.visitId}`)}>
              <Eye /> View visit
            </DropdownMenuItem>
            {actions.canCollect && !voided && (
              <DropdownMenuItem
                variant="destructive"
                disabled={!canVoid}
                title={canVoid ? undefined : deniedMessage("void a charge")}
                onSelect={() => actions.onVoid(charge)}
              >
                <Ban /> Void{!canVoid && <span className="ml-auto text-xs">No permission</span>}
              </DropdownMenuItem>
            )}
          </DropdownMenuContent>
        </DropdownMenu>
      </TableCell>
    </TableRow>
  );
}
