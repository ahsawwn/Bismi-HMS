import { Link } from "react-router-dom";
import { ArrowUpRight, FlaskConical } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { PriorResultsCard } from "./PriorResultsCard";
import { ReportSignatoryCard } from "./ReportSignatoryCard";

export function LabSettingsTab() {
  return (
    <div className="space-y-4">
      <ReportSignatoryCard />
      <PriorResultsCard />
      <div className="grid gap-4 sm:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <FlaskConical className="size-4" aria-hidden="true" /> Test catalog
            </CardTitle>
            <CardDescription>Add tests, edit reference ranges and keep prices current.</CardDescription>
          </CardHeader>
          <CardContent>
            <Button asChild variant="outline">
              <Link to="/labs/tests">Open test catalog <ArrowUpRight /></Link>
            </Button>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
