import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/shared/components/ui/table";
import type { ImportPatientRow } from "../../schemas/patientHistorySchema";

/** The first 10 rows as the file was read, before anything is stored. */
export function ImportPreview({ rows }: { rows: ImportPatientRow[] }) {
  const shown = rows.slice(0, 10);
  return (
    <Card>
      <CardHeader>
        <CardTitle>
          Preview: {shown.length} of {rows.length} rows
        </CardTitle>
      </CardHeader>
      <CardContent className="overflow-x-auto">
        <Table>
          <TableHeader>
            <TableRow>
              {["Line", "Name", "CNIC", "Phone", "Gender", "Age", "Address"].map((title) => (
                <TableHead key={title}>{title}</TableHead>
              ))}
            </TableRow>
          </TableHeader>
          <TableBody>
            {shown.map((row) => (
              <TableRow key={row.line}>
                <TableCell className="tabular">{row.line}</TableCell>
                <TableCell className="font-medium">{row.name || "—"}</TableCell>
                <TableCell className="tabular">{row.cnic || "—"}</TableCell>
                <TableCell className="tabular">{row.phone || "—"}</TableCell>
                <TableCell>{row.gender || "—"}</TableCell>
                <TableCell className="tabular">{row.age || "—"}</TableCell>
                <TableCell>{row.address || "—"}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </CardContent>
    </Card>
  );
}
