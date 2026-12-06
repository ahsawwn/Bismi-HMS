import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { FormMessage } from "@/shared/components/ui/form";

interface LinkedSelectProps {
  label: string;
  placeholder: string;
  value: number | null | undefined;
  items: Array<{ id: number; label: string }>;
  onChange: (value: number | null) => void;
  allowNone?: boolean;
  error?: string;
}

/** Shared doctor/staff link picker for user create and edit dialogs. */
export function LinkedSelect({
  label,
  placeholder,
  value,
  items,
  onChange,
  allowNone = false,
  error,
}: LinkedSelectProps) {
  return (
    <div className="space-y-2">
      <Label>{label}</Label>
      <Select
        value={value === null || value === undefined ? "none" : String(value)}
        onValueChange={(next) => onChange(next === "none" ? null : Number(next))}
      >
        <SelectTrigger><SelectValue placeholder={placeholder} /></SelectTrigger>
        <SelectContent>
          {allowNone && <SelectItem value="none">None</SelectItem>}
          {items.map((item) => (
            <SelectItem key={item.id} value={String(item.id)}>{item.label}</SelectItem>
          ))}
        </SelectContent>
      </Select>
      {error && <FormMessage>{error}</FormMessage>}
    </div>
  );
}
