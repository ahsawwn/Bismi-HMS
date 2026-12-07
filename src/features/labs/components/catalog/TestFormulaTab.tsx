import { useEffect, useMemo, useState } from "react";
import { CheckCircle2, TriangleAlert } from "lucide-react";
import { toast } from "sonner";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Textarea } from "@/shared/components/ui/textarea";
import { useLabTests, useUpdateLabTest } from "../../hooks/useLabs";
import { checkFormula, parseDependencies, testUpdatePayload } from "../../lib/lab-test-form";
import type { LabTest } from "../../schemas/labSchema";

/** Formula editor: live dependency chips, a {{CODE}} inserter and a validate step. */
export function TestFormulaTab({
  test,
  canManage,
  canSetPrice,
}: {
  test: LabTest;
  canManage: boolean;
  canSetPrice: boolean;
}) {
  const tests = useLabTests();
  const update = useUpdateLabTest();
  const [formula, setFormula] = useState(test.formula ?? "");
  const [checked, setChecked] = useState<string | null | undefined>(undefined);
  useEffect(() => setFormula(test.formula ?? ""), [test]);

  const others = useMemo(
    () => (tests.data ?? []).filter((t) => t.code && t.id !== test.id && t.resultType === "numeric"),
    [tests.data, test.id],
  );
  const known = useMemo(() => new Set(others.map((t) => t.code!.toUpperCase())), [others]);
  const deps = parseDependencies(formula);
  const validate = () => setChecked(checkFormula(formula, known, test.code));

  const save = () => {
    const problem = checkFormula(formula, known, test.code);
    setChecked(problem);
    if (problem) return;
    update.mutate(
      { id: test.id, input: testUpdatePayload(test, { formula: formula.trim() }, canSetPrice) },
      { onSuccess: () => toast.success("Formula saved"), onError: (error) => toast.error(error.message) },
    );
  };

  return (
    <div className="space-y-4">
      <div className="grid gap-1.5">
        <Label htmlFor="formula-text">Formula</Label>
        <Textarea
          id="formula-text"
          className="min-h-20 font-mono"
          readOnly={!canManage}
          value={formula}
          placeholder="({{FERR}} / {{TIBC}}) * 100"
          onChange={(event) => {
            setFormula(event.target.value);
            setChecked(undefined);
          }}
        />
        <p className="text-xs text-muted-foreground">
          Uses: {deps.length ? deps.join(", ") : "no tests yet"}. Results are filled in automatically once
          every input has a value; staff cannot type them.
        </p>
      </div>
      <div className="flex flex-wrap gap-1.5">
        {deps.map((code) => (
          <Badge key={code} variant={known.has(code) ? "secondary" : "destructive"} className="font-mono">
            {code}
            {!known.has(code) && " (unknown)"}
          </Badge>
        ))}
      </div>
      {canManage && (
        <div className="flex flex-wrap items-center gap-2">
          <Select value="" onValueChange={(code) => setFormula((f) => `${f}{{${code}}}`)}>
            <SelectTrigger className="w-56" aria-label="Insert a test code">
              <SelectValue placeholder="Insert test code…" />
            </SelectTrigger>
            <SelectContent>
              {others.map((t) => (
                <SelectItem key={t.id} value={t.code!}>
                  <span className="font-mono">{t.code}</span> · {t.name}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <Button type="button" variant="outline" onClick={validate}>Validate</Button>
          <Button type="button" onClick={save} loading={update.isPending}>Save formula</Button>
        </div>
      )}
      {checked !== undefined && (
        <p className={checked ? "flex items-center gap-1.5 text-sm text-destructive" : "flex items-center gap-1.5 text-sm text-primary"}>
          {checked ? <TriangleAlert className="size-4" /> : <CheckCircle2 className="size-4" />}
          {checked ?? "Formula is valid"}
        </p>
      )}
    </div>
  );
}
