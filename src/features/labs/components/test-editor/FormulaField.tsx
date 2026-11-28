import { Badge } from "@/shared/components/ui/badge";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { useLabTests } from "../../hooks/useLabs";
import { parseDependencies } from "../../lib/lab-test-form";

/** "Calculated" toggle + formula input with live dependency chips. */
export function FormulaField({
  calculated,
  onCalculatedChange,
  formula,
  onFormulaChange,
  ownCode,
}: {
  calculated: boolean;
  onCalculatedChange: (next: boolean) => void;
  formula: string | null;
  onFormulaChange: (next: string | null) => void;
  ownCode: string | null;
}) {
  const tests = useLabTests();
  const known = new Set(
    (tests.data ?? []).map((test) => test.code?.toUpperCase()).filter(Boolean),
  );
  const dependencies = parseDependencies(formula);
  const self = ownCode?.trim().toUpperCase();

  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-center gap-2">
        <Checkbox
          id="lab-calculated"
          checked={calculated}
          onCheckedChange={(checked) => onCalculatedChange(checked === true)}
        />
        <Label htmlFor="lab-calculated">Calculated from other tests</Label>
      </div>
      {calculated && (
        <>
          <Input
            aria-label="Formula"
            className="font-mono"
            placeholder="({{HGB}} / {{RBC}}) * 10"
            value={formula ?? ""}
            onChange={(event) => onFormulaChange(event.target.value || null)}
          />
          <p className="text-xs text-muted-foreground">
            Reference other tests by code in double braces. Only + − × ÷ and parentheses.
          </p>
          {dependencies.length > 0 && (
            <div className="flex flex-wrap gap-1.5">
              {dependencies.map((code) => {
                const invalid = code === self || (tests.isSuccess && !known.has(code));
                return (
                  <Badge
                    key={code}
                    variant={invalid ? "destructive" : "secondary"}
                    className="font-mono"
                  >
                    {code}
                    {code === self ? " (self)" : invalid ? " (unknown)" : ""}
                  </Badge>
                );
              })}
            </div>
          )}
        </>
      )}
    </div>
  );
}
