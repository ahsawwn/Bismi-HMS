import { format } from "date-fns";
import { BookOpen } from "lucide-react";
import { Link } from "react-router-dom";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { dailyRecordColumns } from "./components/daily-record-columns";
import { useDailyRecords } from "./hooks/useDailyRecords";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function DailyRecordsPage() {
  const records = useDailyRecords();
  const today = format(new Date(), "yyyy-MM-dd");

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Daily Records"
        description="One Day Book per business date, with a locked total once finalized."
        action={<Button asChild size="sm"><Link to={`/daily-records/${today}`}>Open today</Link></Button>}
      />

      {records.isError ? (
        <EmptyState icon={BookOpen} title="Could not load daily records" description={records.error.message} />
      ) : !records.isPending && (records.data ?? []).length === 0 ? (
        <EmptyState
          icon={BookOpen}
          title="No daily records yet"
          description="Open today to create the first Day Book. Drafts recalculate as entries arrive."
          action={<Button asChild size="sm"><Link to={`/daily-records/${today}`}>Open today</Link></Button>}
        />
      ) : (
        <DataTable
          columns={dailyRecordColumns}
          data={records.data ?? []}
          isLoading={records.isPending}
          searchKey="businessDate"
          searchPlaceholder="Search dates…"
          facetedFilters={[{
            columnId: "status",
            title: "Status",
            options: [
              { label: "Draft", value: "draft" },
              { label: "Finalized", value: "finalized" },
            ],
          }]}
        />
      )}
    </PageContainer>
  );
}
