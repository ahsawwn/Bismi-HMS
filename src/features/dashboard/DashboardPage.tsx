import { LayoutDashboard, RefreshCw } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { DashboardAlerts } from "./components/DashboardAlerts";
import { DayBookBanner } from "./components/DayBookBanner";
import { CategoryDonut } from "./components/CategoryDonut";
import { DoctorLeaderboard, RecentVisits } from "./components/RecentLists";
import { RevenueChart } from "./components/RevenueChart";
import { StatCards } from "./components/StatCards";
import { useDashboardSummary } from "./hooks/useDashboard";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function DashboardPage() {
  const dashboard = useDashboardSummary();

  if (dashboard.isError) {
    return (
      <div className="space-y-6">
        <PageHeader title="Dashboard" description="A daily overview of the hospital." />
        <EmptyState
          icon={LayoutDashboard}
          title="Could not load the dashboard"
          description={dashboard.error.message}
        />
        <Button variant="outline" onClick={() => dashboard.refetch()}>
          <RefreshCw /> Try again
        </Button>
      </div>
    );
  }

  if (!dashboard.data) {
    return (
      <div className="space-y-4">
        <Skeleton className="h-9 w-64" />
        <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
          {Array.from({ length: 4 }).map((_, index) => (
            <Skeleton key={index} className="h-28 w-full" />
          ))}
        </div>
        <Skeleton className="h-72 w-full" />
      </div>
    );
  }

  const summary = dashboard.data;

  return (
    <PageContainer max="full">
      <PageHeader
        title="Dashboard"
        description="A live daily overview of the hospital. Updates automatically every 30 seconds."
        action={
          <Button variant="outline" size="sm" onClick={() => dashboard.refetch()} disabled={dashboard.isFetching}>
            <RefreshCw className={dashboard.isFetching ? "animate-spin" : undefined} /> Refresh
          </Button>
        }
      />
      <DashboardAlerts alerts={summary.alerts} />
      <DayBookBanner dayBook={summary.dayBook} />
      <StatCards summary={summary} />
      {/* 2 columns at lg; 3 at 2xl with the trend chart and activity list spanning 2. */}
      <div className="grid gap-4 lg:grid-cols-2 2xl:grid-cols-3">
        <div className="min-w-0 2xl:col-span-2">
          <RevenueChart data={summary.last7Days} />
        </div>
        <div className="min-w-0">
          <CategoryDonut data={summary.categorySplitToday} />
        </div>
        <div className="min-w-0">
          <DoctorLeaderboard summary={summary} />
        </div>
        <div className="min-w-0 2xl:col-span-2">
          <RecentVisits summary={summary} />
        </div>
      </div>
    </PageContainer>
  );
}
