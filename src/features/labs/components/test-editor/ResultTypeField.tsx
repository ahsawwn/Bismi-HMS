import { Label } from "@/shared/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/shared/components/ui/radio-group";
import { RESULT_TYPES } from "../../schemas/labSchema";

type ResultType = (typeof RESULT_TYPES)[number];

const LABELS: Record<ResultType, string> = {
  numeric: "Numeric",
  text: "Text",
  positive_negative: "Positive / Negative",
};

export function ResultTypeField({
  value,
  onChange,
  lockReason,
}: {
  value: ResultType;
  onChange: (value: ResultType) => void;
  /** Set when results exist: the type can no longer change. */
  lockReason?: string | null;
}) {
  return (
    <div className="flex flex-col gap-1.5">
      <Label>Result type</Label>
      <RadioGroup
        disabled={Boolean(lockReason)}
        value={value}
        onValueChange={(next) => onChange(next as ResultType)}
        className="flex flex-col gap-2.5"
      >
        {RESULT_TYPES.map((type) => (
          <div key={type} className="flex items-center gap-2">
            <RadioGroupItem value={type} id={`result-type-${type}`} />
            <Label htmlFor={`result-type-${type}`} className="font-normal">
              {LABELS[type]}
            </Label>
          </div>
        ))}
      </RadioGroup>
      {lockReason && <p className="text-xs text-muted-foreground">{lockReason}</p>}
    </div>
  );
}
