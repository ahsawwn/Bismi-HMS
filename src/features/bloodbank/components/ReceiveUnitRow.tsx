import { Controller, type Control, type UseFormRegister } from "react-hook-form";
import { Trash2 } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { DatePicker } from "@/shared/components/ui/date-picker";
import { Input } from "@/shared/components/ui/input";
import { moneyInputOptions, MoneyInput } from "@/shared/components/ui/money-input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { componentLabel } from "../lib/bloodbank";
import { BLOOD_GROUPS, COMPONENTS, type ReceiveUnitsInput } from "../schemas/bloodbankSchema";

/** One bag. Expiry left blank = the component's shelf life from collection. */
export function ReceiveUnitRow({ index, control, register, showCost, onRemove, error }: {
  index: number;
  control: Control<ReceiveUnitsInput>;
  register: UseFormRegister<ReceiveUnitsInput>;
  showCost: boolean;
  onRemove?: () => void;
  error?: string;
}) {
  const field = `units.${index}` as const;
  return (
    <div className="grid gap-2 rounded-md border p-2 sm:grid-cols-[1fr_5rem_8rem_9rem_9rem_auto] sm:items-center">
      <Input aria-label="Bag number" placeholder="Bag number" {...register(`${field}.bagNumber`)} />
      <Controller control={control} name={`${field}.bloodGroup`} render={({ field: f }) => (
        <Select value={f.value} onValueChange={f.onChange}>
          <SelectTrigger aria-label="Blood group"><SelectValue /></SelectTrigger>
          <SelectContent>{BLOOD_GROUPS.map((g) => <SelectItem key={g} value={g}>{g}</SelectItem>)}</SelectContent>
        </Select>
      )} />
      <Controller control={control} name={`${field}.component`} render={({ field: f }) => (
        <Select value={f.value} onValueChange={f.onChange}>
          <SelectTrigger aria-label="Component"><SelectValue /></SelectTrigger>
          <SelectContent>{COMPONENTS.map((c) => <SelectItem key={c} value={c}>{componentLabel(c)}</SelectItem>)}</SelectContent>
        </Select>
      )} />
      <Controller control={control} name={`${field}.collectedOn`} render={({ field: f }) => (
        <DatePicker value={f.value || null} onChange={(value) => f.onChange(value ?? "")} maxDate="today" placeholder="Collected" />
      )} />
      <Controller control={control} name={`${field}.expiryOn`} render={({ field: f }) => (
        <DatePicker value={f.value} onChange={f.onChange} minDate="today" placeholder="Expiry (auto)" clearable />
      )} />
      <div className="flex items-center gap-2">
        {showCost && (
          <MoneyInput aria-label="Cost (Rs)" placeholder="Cost" className="w-24"
            {...register(`${field}.costPaise`, moneyInputOptions())} />
        )}
        {onRemove && (
          <Button type="button" variant="ghost" size="icon" aria-label="Remove bag" onClick={onRemove}><Trash2 /></Button>
        )}
      </div>
      {error && <p className="text-sm text-destructive sm:col-span-6">{error}</p>}
    </div>
  );
}
