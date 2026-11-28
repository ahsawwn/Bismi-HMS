import { Link } from "react-router-dom";
import { ArrowUpRight, FlaskConical, Layers3 } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";

export function LabSettingsTab() {
  return (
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
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Layers3 className="size-4" aria-hidden="true" /> Test profiles
          </CardTitle>
          <CardDescription>Group tests into reusable ordering panels.</CardDescription>
        </CardHeader>
        <CardContent>
          <Button asChild variant="outline">
            <Link to="/labs/profiles">Open test profiles <ArrowUpRight /></Link>
          </Button>
        </CardContent>
      </Card>
    </div>
  );
}
