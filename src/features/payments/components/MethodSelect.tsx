import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "@/shared/components/ui/select";
import { PAYMENT_METHODS } from "../lib/methods";

/** Payment method picker; `extra` adds a first choice such as "All methods". */
export function MethodSelect({
  id, value, onChange, extra,
}: {
  id?: string;
  value: string;
  onChange: (value: string) => void;
  extra?: { value: string; label: string };
}) {
  return (
    <Select value={value} onValueChange={onChange}>
      <SelectTrigger id={id} className="w-full"><SelectValue /></SelectTrigger>
      <SelectContent>
        {extra && <SelectItem value={extra.value}>{extra.label}</SelectItem>}
        {PAYMENT_METHODS.map((method) => (
          <SelectItem key={method.value} value={method.value}>{method.label}</SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
