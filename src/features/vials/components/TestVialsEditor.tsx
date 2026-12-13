import { useEffect, useState } from "react";
import { Plus, TestTubes, X } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import type { TestVial } from "../api/vialApi";
import { useSetTestVials, useTestVials, useVialTypes } from "../hooks/useVials";
import { CapDot } from "./CapDot";

/** Which tubes a test is drawn into. Saved on its own, apart from the test form. */
export function TestVialsEditor({ labTestId }: { labTestId: number }) {
  const saved = useTestVials(labTestId);
  const types = useVialTypes();
  const save = useSetTestVials();
  const [rows, setRows] = useState<TestVial[]>([]);
  const [dirty, setDirty] = useState(false);

  useEffect(() => {
    if (saved.data) {
      setRows(saved.data);
      setDirty(false);
    }
  }, [saved.data]);

  const change = (next: TestVial[]) => {
    setRows(next);
    setDirty(true);
  };
  const update = (index: number, patch: Partial<TestVial>) =>
    change(rows.map((row, at) => (at === index ? { ...row, ...patch } : row)));
  const unused = (types.data ?? []).filter((type) => !rows.some((row) => row.vialTypeId === type.id));

  function add() {
    const type = unused[0];
    if (!type) return;
    const row = { vialTypeId: type.id, vialTypeName: type.name, capColor: type.capColor, notes: null, quantity: 1 };
    change([...rows, { ...row, volumeMl: type.defaultVolumeMl ?? 3 }]);
  }

  function submit() {
    save.mutate(
      { labTestId, vials: rows },
      { onSuccess: () => toast.success("Sample tubes saved"), onError: (error) => toast.error(error.message) },
    );
  }

  return (
    <div className="space-y-3 rounded-lg border p-4">
      <div className="flex items-center gap-2 text-sm font-medium">
        <TestTubes className="size-4" /> Sample tubes
      </div>
      {rows.length === 0 && (
        <p className="text-sm text-muted-foreground">
          No tube set. The desk will not be told what to draw for this test.
        </p>
      )}
      {rows.map((row, index) => (
        <div key={row.vialTypeId} className="grid grid-cols-[minmax(0,1fr)_6rem_5rem_auto] items-center gap-2">
          <Select
            value={String(row.vialTypeId)}
            onValueChange={(value) => {
              const type = types.data?.find((item) => item.id === Number(value));
              if (type) update(index, { vialTypeId: type.id, vialTypeName: type.name, capColor: type.capColor });
            }}
          >
            <SelectTrigger aria-label="Tube type">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {(types.data ?? [])
                .filter((type) => type.id === row.vialTypeId || unused.includes(type))
                .map((type) => (
                  <SelectItem key={type.id} value={String(type.id)}>
                    <CapDot color={type.capColor} /> {type.name}
                  </SelectItem>
                ))}
            </SelectContent>
          </Select>
          <Input
            aria-label="Volume (mL)"
            inputMode="decimal"
            className="tabular"
            value={String(row.volumeMl)}
            onChange={(event) => update(index, { volumeMl: Number(event.target.value) || 0 })}
          />
          <Input
            aria-label="Tubes"
            inputMode="numeric"
            className="tabular"
            value={String(row.quantity)}
            onChange={(event) => update(index, { quantity: Number(event.target.value) || 1 })}
          />
          <Button type="button" size="icon" variant="ghost" aria-label="Remove tube"
            onClick={() => change(rows.filter((_, at) => at !== index))}>
            <X />
          </Button>
        </div>
      ))}
      {rows.length > 0 && <p className="text-xs text-muted-foreground">Volume in mL, then number of tubes.</p>}
      <div className="flex gap-2">
        <Button type="button" size="sm" variant="outline" onClick={add} disabled={unused.length === 0}>
          <Plus /> Add tube
        </Button>
        <Button type="button" size="sm" onClick={submit} disabled={!dirty} loading={save.isPending}>
          Save tubes
        </Button>
      </div>
    </div>
  );
}
