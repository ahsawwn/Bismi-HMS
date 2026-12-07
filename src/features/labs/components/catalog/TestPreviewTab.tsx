import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/shared/components/ui/table";
import type { LabTest } from "../../schemas/labSchema";
import { sampleValue, valueText, whoText } from "./range-text";

/** How the test reads on a report, one sample patient per range. */
export function TestPreviewTab({ test }: { test: LabTest }) {
  const rows = test.ranges.length ? test.ranges : [undefined];
  return (
    <div className="space-y-3">
      <p className="text-sm text-muted-foreground">
        Sample values sit inside each range. On the printed report the matching range is picked by the
        patient's gender and age.
      </p>
      <div className="overflow-hidden rounded-lg border">
        <div className="border-b bg-muted/50 px-3 py-2 text-xs font-semibold uppercase tracking-wide text-muted-foreground">
          {test.category ?? "Report"}
        </div>
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Test</TableHead>
              <TableHead>Result</TableHead>
              <TableHead>Unit</TableHead>
              <TableHead>Reference</TableHead>
              <TableHead>Patient</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {rows.map((range, index) => (
              <TableRow key={index}>
                <TableCell className="font-medium">{test.name}</TableCell>
                <TableCell className="tabular">{range ? sampleValue(range) : "—"}</TableCell>
                <TableCell>{range?.unit ?? test.unit ?? ""}</TableCell>
                <TableCell className="tabular">
                  {range
                    ? test.resultType === "positive_negative"
                      ? "Expected: Negative"
                      : test.resultType === "text"
                        ? ""
                        : valueText(range)
                    : (test.referenceRange ?? "")}
                </TableCell>
                <TableCell className="text-muted-foreground">{range ? whoText(range) : "Any"}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
      {test.formula && (
        <p className="text-xs text-muted-foreground">
          Calculated automatically from <span className="font-mono">{test.formula}</span>.
        </p>
      )}
    </div>
  );
}
