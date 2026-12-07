import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";

const NONE = "__none";

/** Select over numeric ids; `optional` adds a "None" entry mapped to null. */
export function IdSelect({
  id,
  value,
  onChange,
  options,
  optional,
  placeholder = "Choose…",
}: {
  id: string;
  value: number | null;
  onChange: (value: number | null) => void;
  options: { id: number; label: string }[];
  optional?: boolean;
  placeholder?: string;
}) {
  return (
    <Select
      value={value == null ? (optional ? NONE : "") : String(value)}
      onValueChange={(next) => onChange(next === NONE ? null : Number(next))}
    >
      <SelectTrigger id={id} className="w-full"><SelectValue placeholder={placeholder} /></SelectTrigger>
      <SelectContent>
        {optional && <SelectItem value={NONE}>None</SelectItem>}
        {options.map((option) => (
          <SelectItem key={option.id} value={String(option.id)}>{option.label}</SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}

/** Select over string enums with an optional "Not set" entry. */
export function TextSelect<T extends string>({
  id,
  value,
  onChange,
  options,
  label,
}: {
  id: string;
  value: T | null;
  onChange: (value: T | null) => void;
  options: readonly T[];
  label: (value: T) => string;
}) {
  return (
    <Select value={value ?? NONE} onValueChange={(next) => onChange(next === NONE ? null : (next as T))}>
      <SelectTrigger id={id} className="w-full"><SelectValue /></SelectTrigger>
      <SelectContent>
        <SelectItem value={NONE}>Not set</SelectItem>
        {options.map((option) => <SelectItem key={option} value={option}>{label(option)}</SelectItem>)}
      </SelectContent>
    </Select>
  );
}
