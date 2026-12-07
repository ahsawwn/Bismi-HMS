import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";

/** A fixed list that still shows a stored value outside the list. */
export function ChoiceSelect({
  id,
  value,
  options,
  onChange,
  placeholder,
}: {
  id?: string;
  value: string | null;
  options: readonly string[];
  onChange: (value: string | null) => void;
  placeholder: string;
}) {
  const extra = value && !options.includes(value) ? [value] : [];
  return (
    <Select value={value ?? "__none"} onValueChange={(next) => onChange(next === "__none" ? null : next)}>
      <SelectTrigger id={id} className="w-full pointer-coarse:h-11">
        <SelectValue placeholder={placeholder} />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="__none">{placeholder}</SelectItem>
        {[...options, ...extra].map((option) => (
          <SelectItem key={option} value={option}>{option}</SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
