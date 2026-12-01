import type { Table } from "@tanstack/react-table";
import { Download } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { downloadCsv, toCsv } from "@/shared/lib/csv";

export interface CsvExport<TData> {
  filename: string;
  header: string[];
  row: (row: TData) => string[];
}

/** Exports every filtered row in the order shown, not just this page. */
export function DataTableCsvButton<TData>({
  table,
  csv,
}: {
  table: Table<TData>;
  csv: CsvExport<TData>;
}) {
  const rows = table.getSortedRowModel().rows;
  return (
    <Button
      type="button"
      size="sm"
      variant="outline"
      className="ml-auto h-8"
      disabled={rows.length === 0}
      onClick={() => {
        downloadCsv(csv.filename, toCsv([csv.header, ...rows.map((row) => csv.row(row.original))]));
        toast.success(`Exported ${rows.length} ${rows.length === 1 ? "row" : "rows"}`);
      }}
    >
      <Download /> Export CSV
    </Button>
  );
}
