import { useState } from "react";
import { Download, FileUp } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { downloadCsv, toCsv } from "@/shared/lib/csv";
import { useImportPatients } from "../../hooks/usePatients";
import { IMPORT_HEADER, toImportRows } from "../../lib/parseCsv";
import type { ImportPatientRow, ImportReport } from "../../schemas/patientHistorySchema";
import { ImportPreview } from "./ImportPreview";
import { ImportReportCard } from "./ImportReportCard";

/** Paper records → CSV → preview → import. Nothing is stored before Import. */
export function ImportPatientsTab() {
  const [rows, setRows] = useState<ImportPatientRow[]>([]);
  const [report, setReport] = useState<{ result: ImportReport; done: boolean } | null>(null);
  const importPatients = useImportPatients();

  function run(next: ImportPatientRow[], dryRun: boolean) {
    importPatients.mutate(
      { rows: next, dryRun },
      {
        onSuccess: (result) => {
          setReport({ result, done: !dryRun });
          if (dryRun) return;
          setRows([]);
          toast.success(`${result.imported} patients imported`);
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  async function onFile(file: File | undefined) {
    setRows([]);
    setReport(null);
    if (!file) return;
    try {
      const next = toImportRows(await file.text());
      if (next.length === 0) throw new Error("The file has no patient rows");
      setRows(next);
      run(next, true);
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not read the file");
    }
  }

  return (
    <div className="space-y-4">
      <Card>
        <CardHeader>
          <CardTitle>Import Patients CSV</CardTitle>
          <CardDescription>
            Columns: name, cnic (may be blank), phone, gender, age, and optionally address and
            notes. A CNIC already on file is skipped. Save CNIC and phone columns as Text in Excel.
          </CardDescription>
        </CardHeader>
        <CardContent className="flex flex-wrap items-end gap-3">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="import-patients-file">CSV file</Label>
            <Input
              id="import-patients-file"
              type="file"
              accept=".csv,text/csv"
              onChange={(event) => void onFile(event.target.files?.[0])}
            />
          </div>
          <Button
            type="button"
            variant="outline"
            onClick={() => downloadCsv("patients-template.csv", toCsv([IMPORT_HEADER]))}
          >
            <Download /> Template
          </Button>
        </CardContent>
      </Card>
      {rows.length > 0 && <ImportPreview rows={rows} />}
      {report && <ImportReportCard report={report.result} done={report.done} />}
      {rows.length > 0 && report && !report.done && (
        <Button
          type="button"
          loading={importPatients.isPending}
          disabled={report.result.imported === 0}
          onClick={() => run(rows, false)}
        >
          <FileUp /> Import {report.result.imported} patients
        </Button>
      )}
    </div>
  );
}
