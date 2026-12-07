import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { formatMoney } from "@/shared/lib/utils";
import { setSurgeryCharges } from "../../api/otApi";
import { useOtAccess } from "../../hooks/useOtAccess";
import { useSurgeryMutation } from "../../hooks/useOtMutations";
import { chargesFormSchema, type ChargesForm } from "../../schemas/otForms";
import type { SurgeryDetail } from "../../schemas/otSchema";

const FIELDS = [
  ["surgeryChargePaise", "Surgery"],
  ["otChargePaise", "OT charges"],
  ["anesthesiaChargePaise", "Anesthesia"],
] as const;

/** Finance roles only: the visit charges this surgery added. Paid charges change only through a reversal. */
export function BillingCard({ detail }: { detail: SurgeryDetail }) {
  const access = useOtAccess();
  const { surgery, charges } = detail;
  const form = useForm<ChargesForm>({
    resolver: zodResolver(chargesFormSchema),
    values: {
      surgeryChargePaise: surgery.surgeryChargePaise ?? 0,
      otChargePaise: surgery.otChargePaise ?? 0,
      anesthesiaChargePaise: surgery.anesthesiaChargePaise ?? 0,
    },
  });
  const save = useSurgeryMutation((input: ChargesForm) => setSurgeryCharges(surgery.id, input), "Charges saved");
  if (!access.seesMoney || charges === null) return null;
  const live = charges.filter((charge) => charge.status !== "voided");
  const total = live.reduce((sum, charge) => sum + charge.amountPaise, 0);

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base">Billing</CardTitle>
        <CardDescription>These charges are on the visit invoice. Collect them at the desk.</CardDescription>
      </CardHeader>
      <CardContent className="space-y-4">
        <ul className="space-y-1 text-sm">
          {charges.map((charge) => (
            <li key={charge.id} className="flex items-center justify-between gap-2">
              <span className={charge.status === "voided" ? "text-muted-foreground line-through" : undefined}>{charge.description}</span>
              <span className="flex items-center gap-2">
                <Badge variant="outline" className="capitalize">{charge.status}</Badge>
                <span className="tabular">{formatMoney(charge.amountPaise)}</span>
              </span>
            </li>
          ))}
          <li className="flex justify-between border-t pt-1 font-medium"><span>Total</span><span className="tabular">{formatMoney(total)}</span></li>
        </ul>
        {access.canPrice && surgery.status !== "cancelled" && (
          <form className="grid gap-2 sm:grid-cols-3" onSubmit={form.handleSubmit((input) => save.mutate(input))}>
            {FIELDS.map(([name, label]) => (
              <div key={name} className="grid gap-1.5">
                <Label htmlFor={`bill-${name}`}>{label}</Label>
                <Controller control={form.control} name={name} render={({ field }) => (
                  <ControlledMoneyInput id={`bill-${name}`} value={field.value} onChange={field.onChange} />
                )} />
              </div>
            ))}
            <div className="flex justify-end sm:col-span-3">
              <Button type="submit" size="sm" variant="outline" loading={save.isPending}>Update charges</Button>
            </div>
          </form>
        )}
      </CardContent>
    </Card>
  );
}
