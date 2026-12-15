import { Link } from "react-router-dom";
import { ArrowUpRight, FlaskConical, Sparkles } from "lucide-react";

import { SeedTestsButton } from "@/features/labs/components/catalog/SeedTestsButton";
import { TurnaroundSettingsCard } from "@/features/walkin-lab/components/TurnaroundSettingsCard";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { LabReportContentCard } from "./LabReportContentCard";
import { PriorResultsCard } from "./PriorResultsCard";
import { ReportSignatoryCard } from "./ReportSignatoryCard";

export function LabSettingsTab() {
  return (
    <div className="space-y-4">
      <ReportSignatoryCard />
      <PriorResultsCard />
      <LabReportContentCard />
      <TurnaroundSettingsCard />
      <div className="grid gap-4 sm:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <FlaskConical className="size-4" aria-hidden="true" /> Test catalog
            </CardTitle>
            <CardDescription>
              Browse tests by category, edit reference ranges and formulas, and update prices in bulk.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <Button asChild variant="outline">
              <Link to="/labs/tests">Open test catalog <ArrowUpRight /></Link>
            </Button>
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <Sparkles className="size-4" aria-hidden="true" /> Common tests
            </CardTitle>
            <CardDescription>
              For a new hospital: CBC, LFT, RFT, Lipid, TFT, Diabetes, Urine Complete, Dengue and Typhoid.
              Existing tests are never duplicated.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <SeedTestsButton />
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
