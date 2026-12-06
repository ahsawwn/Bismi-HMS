import { Checkbox } from "@/shared/components/ui/checkbox";
import { DatePicker } from "@/shared/components/ui/date-picker";
import { Label } from "@/shared/components/ui/label";
import { Tabs, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import {
  billingStatusFilterSchema, type ChargeFilter,
} from "../schemas/patientBillingSchema";

const STATUSES = [
  { value: "all", label: "All" },
  { value: "unpaid", label: "Unpaid" },
  { value: "partial", label: "Partially paid" },
  { value: "paid", label: "Paid" },
] as const;

export function BillingFilters({
  filter, onChange,
}: {
  filter: ChargeFilter;
  onChange: (filter: ChargeFilter) => void;
}) {
  return (
    <div className="flex flex-wrap items-end gap-3">
      <Tabs
        value={filter.status}
        onValueChange={(value) => onChange({ ...filter, status: billingStatusFilterSchema.parse(value) })}
      >
        <TabsList>
          {STATUSES.map((status) => (
            <TabsTrigger key={status.value} value={status.value}>{status.label}</TabsTrigger>
          ))}
        </TabsList>
      </Tabs>
      <div className="grid gap-1.5">
        <Label htmlFor="billing-from">From</Label>
        <DatePicker
          id="billing-from"
          value={filter.from}
          maxDate="today"
          clearable
          onChange={(from) => onChange({ ...filter, from })}
        />
      </div>
      <div className="grid gap-1.5">
        <Label htmlFor="billing-to">To</Label>
        <DatePicker
          id="billing-to"
          value={filter.to}
          clearable
          onChange={(to) => onChange({ ...filter, to })}
        />
      </div>
      <Label className="flex h-9 items-center gap-2 font-normal">
        <Checkbox
          checked={filter.includeVoided}
          onCheckedChange={(checked) => onChange({ ...filter, includeVoided: checked === true })}
        />
        Include voided
      </Label>
    </div>
  );
}
