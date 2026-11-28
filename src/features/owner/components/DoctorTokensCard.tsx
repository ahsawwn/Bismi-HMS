import { Stethoscope } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import type { DoctorTokens } from "../schemas/ownerSchema";

export function DoctorTokensCard({ doctors }: { doctors: DoctorTokens[] }) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Doctors today</CardTitle>
      </CardHeader>
      <CardContent>
        {doctors.length === 0 ? (
          <EmptyState icon={Stethoscope} title="No tokens yet" description="Tokens issued today appear here." />
        ) : (
          <table className="w-full text-sm">
            <thead className="text-muted-foreground">
              <tr className="border-b">
                <th className="py-2 text-left font-medium">Doctor</th>
                <th className="py-2 text-right font-medium">Waiting</th>
                <th className="py-2 text-right font-medium">In consult</th>
                <th className="py-2 text-right font-medium">Done</th>
              </tr>
            </thead>
            <tbody>
              {doctors.map((d) => (
                <tr key={d.doctorId} className="border-b last:border-0">
                  <td className="py-2">{d.doctorName}</td>
                  <td className="tabular py-2 text-right">{d.waiting}</td>
                  <td className="tabular py-2 text-right">{d.inConsult}</td>
                  <td className="tabular py-2 text-right">{d.done}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </CardContent>
    </Card>
  );
}
