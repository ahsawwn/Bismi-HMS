import { Label } from "@/shared/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/components/ui/select";
import { useCallTargets } from "../hooks/useNotificationCenter";
import { FormMessage } from "@/shared/components/ui/form";

interface CallTargetSelectProps {
  enabled: boolean;
  value: number;
  onChange: (id: number) => void;
  error?: string;
}

/** Active colleagues (never the caller), loaded only while the dialog is open. */
export function CallTargetSelect({ enabled, value, onChange, error }: CallTargetSelectProps) {
  const targets = useCallTargets(enabled);
  return (
    <div className="flex flex-col gap-1.5">
      <Label htmlFor="call-staff-target">Who</Label>
      <Select
        value={value > 0 ? String(value) : ""}
        onValueChange={(next) => onChange(Number(next))}
        disabled={targets.isPending || targets.isError}
      >
        <SelectTrigger id="call-staff-target" className="w-full" aria-invalid={error ? true : undefined}>
          <SelectValue placeholder={targets.isPending ? "Loading staff…" : "Choose a staff member"} />
        </SelectTrigger>
        <SelectContent>
          {(targets.data ?? []).map((target) => (
            <SelectItem key={target.id} value={String(target.id)}>
              {target.fullName} · {target.roleLabel}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      {targets.isError && <FormMessage>{targets.error.message}</FormMessage>}
      {error && <FormMessage>{error}</FormMessage>}
    </div>
  );
}
