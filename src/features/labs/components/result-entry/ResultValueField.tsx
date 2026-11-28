import { Badge } from "@/shared/components/ui/badge";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/components/ui/select";
import type { LabOrderItem } from "../../schemas/labSchema";
import { classifyResult, formatRange, textOptions } from "./range-status";

const STATUS_LABEL = { low: "Low", normal: "Normal", high: "High" } as const;

/** Value input that adapts to the test's result type and shows the resolved range. */
export function ResultValueField({
  item,
  value,
  onChange,
  disabled,
}: {
  item: LabOrderItem;
  value: string;
  onChange: (value: string) => void;
  disabled: boolean;
}) {
  const id = `result-${item.id}`;
  const range = item.referenceRange ?? null;
  const rangeText = formatRange(range);
  const status = item.resultType === "numeric" ? classifyResult(value, range) : null;
  const options = item.resultType === "numeric" ? [] : textOptions(item);

  return (
    <div className="space-y-1">
      <div className="flex items-center gap-2">
        <Label htmlFor={id}>Result value</Label>
        {item.isCalculated && <Badge variant="outline">auto</Badge>}
        {status && (
          <Badge variant={status === "normal" ? "secondary" : "destructive"}>
            {STATUS_LABEL[status]}
          </Badge>
        )}
      </div>
      {item.isCalculated ? (
        <Input id={id} value={value || "—"} readOnly disabled className="tabular" />
      ) : options.length > 0 ? (
        <Select value={value || undefined} onValueChange={onChange} disabled={disabled}>
          <SelectTrigger id={id} className="w-full">
            <SelectValue placeholder="Select result" />
          </SelectTrigger>
          <SelectContent>
            {options.map((option) => (
              <SelectItem key={option} value={option}>{option}</SelectItem>
            ))}
          </SelectContent>
        </Select>
      ) : (
        <Input
          id={id}
          value={value}
          onChange={(event) => onChange(event.target.value)}
          disabled={disabled}
          inputMode={item.resultType === "numeric" ? "decimal" : undefined}
          className="tabular"
        />
      )}
      {rangeText && <p className="text-xs text-muted-foreground">Ref: {rangeText}</p>}
      {item.isCalculated && item.pendingInputs.length > 0 && (
        <p className="text-xs text-muted-foreground">Pending: {item.pendingInputs.join(", ")}</p>
      )}
    </div>
  );
}
