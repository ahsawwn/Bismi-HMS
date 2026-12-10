import { Link } from "react-router-dom";

import { Skeleton } from "@/shared/components/ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/shared/components/ui/table";
import { formatMoney } from "@/shared/lib/utils";
import { useEarningsVisits } from "../hooks/useEarnings";
import type { EarningsRow } from "../schemas/earningsSchema";

/** The visits behind one row's share (row expand on /earnings). */
export function EarningsVisitsTable({ row }: { row: EarningsRow }) {
  const visits = useEarningsVisits(row.subjectType, row.subjectId, row.date);
  if (visits.isPending) return <Skeleton className="h-16 w-full" />;
  if (visits.isError) return <p className="text-sm text-destructive">{visits.error.message}</p>;
  if (visits.data.length === 0) return <p className="text-sm text-muted-foreground">No billed visits on this day.</p>;
  const doctor = row.subjectType === "doctor";
  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead>Visit</TableHead>
          <TableHead>Patient</TableHead>
          {!doctor && <TableHead>Doctor</TableHead>}
          {doctor && <TableHead className="text-right">Consult</TableHead>}
          <TableHead className="text-right">Lab</TableHead>
          {doctor && <TableHead className="text-right">Home visit</TableHead>}
          <TableHead className="text-right">Share</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {visits.data.map((visit) => (
          <TableRow key={visit.visitId}>
            <TableCell>
              <Link className="underline-offset-4 hover:underline" to={`/visits/${visit.visitId}`}>#{visit.visitId}</Link>
              {visit.visitType === "home_visit" && <span className="ml-2 text-xs text-muted-foreground">home</span>}
            </TableCell>
            <TableCell>{visit.patientName}</TableCell>
            {!doctor && <TableCell>{visit.doctorName ?? "Walk-in"}</TableCell>}
            {doctor && <TableCell className="text-right tabular">{formatMoney(visit.consultationPaise)}</TableCell>}
            <TableCell className="text-right tabular">{formatMoney(visit.labPaise)}</TableCell>
            {doctor && <TableCell className="text-right tabular">{formatMoney(visit.homeVisitPaise)}</TableCell>}
            <TableCell className="text-right font-medium tabular">{formatMoney(visit.sharePaise)}</TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
