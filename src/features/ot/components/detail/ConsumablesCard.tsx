import { zodResolver } from "@hookform/resolvers/zod";
import { Plus, Trash2 } from "lucide-react";
import { Controller, useForm } from "react-hook-form";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { FieldError } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/shared/components/ui/table";
import { formatMoney } from "@/shared/lib/utils";
import { addConsumable, removeConsumable } from "../../api/otApi";
import { useOtAccess } from "../../hooks/useOtAccess";
import { useSurgeryMutation } from "../../hooks/useOtMutations";
import { consumableFormSchema, type ConsumableForm } from "../../schemas/otForms";
import type { SurgeryDetail } from "../../schemas/otSchema";

const EMPTY: ConsumableForm = { name: "", quantity: 1, unitPricePaise: 0, isImplant: false, lotNumber: "", notes: "" };

/** Consumables and implants (implants carry a lot number). Priced items become OT charges. */
export function ConsumablesCard({ detail }: { detail: SurgeryDetail }) {
  const { surgery, consumables } = detail;
  const access = useOtAccess();
  const form = useForm<ConsumableForm>({ resolver: zodResolver(consumableFormSchema), defaultValues: EMPTY });
  const add = useSurgeryMutation((input: ConsumableForm) => addConsumable(surgery.id, input), "Item added");
  const remove = useSurgeryMutation((id: number) => removeConsumable(id), "Item removed");
  const editable = access.canSchedule && !surgery.surgeonSignatureAt && surgery.status !== "cancelled";
  const errors = form.formState.errors;

  return (
    <Card>
      <CardHeader><CardTitle className="text-base">Consumables and implants</CardTitle></CardHeader>
      <CardContent className="space-y-4">
        {consumables.length === 0 ? (
          <p className="text-sm text-muted-foreground">Nothing recorded.</p>
        ) : (
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Item</TableHead><TableHead className="text-right">Qty</TableHead><TableHead>Lot</TableHead>
                {access.seesMoney && <TableHead className="text-right">Total</TableHead>}
                {access.isAdmin && editable && <TableHead />}
              </TableRow>
            </TableHeader>
            <TableBody>
              {consumables.map((item) => (
                <TableRow key={item.id}>
                  <TableCell>{item.name}{item.isImplant && <span className="text-muted-foreground"> (implant)</span>}</TableCell>
                  <TableCell className="tabular text-right">{item.quantity}</TableCell>
                  <TableCell>{item.lotNumber ?? "—"}</TableCell>
                  {access.seesMoney && <TableCell className="tabular text-right">{item.totalPaise == null ? "—" : formatMoney(item.totalPaise)}</TableCell>}
                  {access.isAdmin && editable && (
                    <TableCell className="text-right">
                      <Button size="icon" variant="ghost" aria-label={`Remove ${item.name}`} onClick={() => remove.mutate(item.id)}><Trash2 /></Button>
                    </TableCell>
                  )}
                </TableRow>
              ))}
            </TableBody>
          </Table>
        )}
        {editable && (
          <form className="grid gap-2 rounded-md border p-3 sm:grid-cols-2"
            onSubmit={form.handleSubmit((input) => add.mutate(input, { onSuccess: () => form.reset(EMPTY) }))}>
            <div className="grid gap-1.5 sm:col-span-2">
              <Label htmlFor="cons-name">Item</Label>
              <Input id="cons-name" placeholder="Suture 3-0 Vicryl" {...form.register("name")} />
              <FieldError message={errors.name?.message} />
            </div>
            <div className="grid gap-1.5">
              <Label htmlFor="cons-qty">Quantity</Label>
              <Input id="cons-qty" type="number" min={1} className="tabular" {...form.register("quantity", { valueAsNumber: true })} />
            </div>
            {access.canPrice && (
              <div className="grid gap-1.5">
                <Label htmlFor="cons-price">Unit price</Label>
                <Controller control={form.control} name="unitPricePaise" render={({ field }) => (
                  <ControlledMoneyInput id="cons-price" value={field.value} onChange={field.onChange} />
                )} />
              </div>
            )}
            <Label className="flex items-center gap-2 font-normal">
              <Controller control={form.control} name="isImplant" render={({ field }) => (
                <Checkbox checked={field.value} onCheckedChange={(checked) => field.onChange(checked === true)} />
              )} />
              Implant (needs lot number)
            </Label>
            <div className="grid gap-1.5">
              <Label htmlFor="cons-lot">Lot number</Label>
              <Input id="cons-lot" {...form.register("lotNumber")} />
              <FieldError message={errors.lotNumber?.message} />
            </div>
            <div className="sm:col-span-2 flex justify-end">
              <Button type="submit" size="sm" loading={add.isPending}><Plus /> Add item</Button>
            </div>
          </form>
        )}
      </CardContent>
    </Card>
  );
}
