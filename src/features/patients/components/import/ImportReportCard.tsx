import { Badge } from "@/shared/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import type { ImportReport } from "../../schemas/patientHistorySchema";

/** What will be (or was) imported, and every row left out with its reason. */
export function ImportReportCard({ report, done }: { report: ImportReport; done: boolean }) {
  const duplicates = report.issues.filter((issue) => issue.kind === "duplicate").length;
  const invalid = report.issues.length - duplicates;
  return (
    <Card>
      <CardHeader>
        <CardTitle>
          {report.imported} of {report.total} rows {done ? "imported" : "can be imported"}
        </CardTitle>
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        <p className="text-muted-foreground">
          {duplicates} skipped as duplicates, {invalid} need fixing.
        </p>
        {report.issues.length > 0 && (
          <ul className="max-h-72 divide-y overflow-y-auto rounded-lg border">
            {report.issues.map((issue) => (
              <li key={issue.line} className="flex flex-wrap items-baseline gap-x-3 px-3 py-2">
                <span className="tabular text-muted-foreground">Line {issue.line}</span>
                <span className="font-medium">{issue.name || "—"}</span>
                <span className="min-w-0 flex-1">{issue.reason}</span>
                <Badge variant={issue.kind === "invalid" ? "destructive" : "secondary"}>
                  {issue.kind}
                </Badge>
              </li>
            ))}
          </ul>
        )}
      </CardContent>
    </Card>
  );
}
