import { useEffect } from "react";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/shared/components/ui/table";
import { useUpdateLabTest } from "../../hooks/useLabs";
import { testToForm, testUpdatePayload } from "../../lib/lab-test-form";
import type { LabTest, UpdateLabTestInput } from "../../schemas/labSchema";
import { RangesEditor } from "../test-editor/RangesEditor";
import { valueText, whoText } from "./range-text";

function ReadOnlyRanges({ test }: { test: LabTest }) {
  if (test.ranges.length === 0) {
    return <p className="text-sm text-muted-foreground">No structured ranges.</p>;
  }
  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead>Applies to</TableHead>
          <TableHead>Values</TableHead>
          <TableHead>Unit</TableHead>
          <TableHead>Notes</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {test.ranges.map((range, index) => (
          <TableRow key={range.id ?? index}>
            <TableCell>{whoText(range)}</TableCell>
            <TableCell className="tabular">{valueText(range)}</TableCell>
            <TableCell>{range.unit ?? test.unit ?? ""}</TableCell>
            <TableCell className="text-muted-foreground">{range.notes ?? ""}</TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}

/** Inline range editing; saves the whole test with only the ranges changed. */
export function TestRangesTab({
  test,
  canManage,
  canSetPrice,
}: {
  test: LabTest;
  canManage: boolean;
  canSetPrice: boolean;
}) {
  const update = useUpdateLabTest();
  const form = useForm<UpdateLabTestInput>({ defaultValues: testToForm(test) });
  useEffect(() => form.reset(testToForm(test)), [test, form]);

  if (!canManage) return <ReadOnlyRanges test={test} />;

  const save = form.handleSubmit((values) =>
    update.mutate(
      { id: test.id, input: testUpdatePayload(test, { ranges: values.ranges }, canSetPrice) },
      {
        onSuccess: () => toast.success("Reference ranges saved"),
        onError: (error) => toast.error(error.message),
      },
    ),
  );

  return (
    <form onSubmit={save} className="space-y-4">
      <RangesEditor
        key={test.id + ":" + test.ranges.length}
        control={form.control}
        numeric={test.resultType === "numeric"}
      />
      <div className="flex justify-end gap-2">
        <Button
          type="button"
          variant="outline"
          disabled={!form.formState.isDirty || update.isPending}
          onClick={() => form.reset(testToForm(test))}
        >
          Discard
        </Button>
        <Button type="submit" loading={update.isPending} disabled={!form.formState.isDirty}>
          Save ranges
        </Button>
      </div>
    </form>
  );
}
