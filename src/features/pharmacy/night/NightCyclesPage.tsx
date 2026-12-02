import { useState } from "react";
import { format, subDays } from "date-fns";
import { Link } from "react-router-dom";
import { ArrowLeft, History } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { DatePicker } from "@/shared/components/ui/date-picker";
import { Label } from "@/shared/components/ui/label";
import { cycleColumns } from "./components/cycle-columns";
import { CycleDetailSheet } from "./components/CycleDetailSheet";
import { DiscrepancyPanel } from "./components/DiscrepancyPanel";
import { useNightCycles } from "./hooks/useNight";

const today = format(new Date(), "yyyy-MM-dd");

export default function NightCyclesPage() {
  const [from, setFrom] = useState(format(subDays(new Date(), 30), "yyyy-MM-dd"));
  const [to, setTo] = useState(today);
  const [selected, setSelected] = useState<number | null>(null);
  const cycles = useNightCycles(from, to);

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Night cycle history"
        description="Each night's restock, dispensing, returns and discards. Click a night for every movement."
        action={
          <Button asChild variant="outline" size="sm">
            <Link to="/pharmacy/night"><ArrowLeft /> Night pharmacy</Link>
          </Button>
        }
      />
      <div className="flex flex-wrap items-end gap-4">
        <div className="grid gap-1.5">
          <Label htmlFor="cycles-from">From</Label>
          <DatePicker id="cycles-from" value={from} onChange={(value) => value && setFrom(value)} />
        </div>
        <div className="grid gap-1.5">
          <Label htmlFor="cycles-to">To</Label>
          <DatePicker id="cycles-to" value={to} onChange={(value) => value && setTo(value)} />
        </div>
      </div>
      {!cycles.isPending && cycles.data?.length === 0 ? (
        <EmptyState icon={History} title="No night cycles in this period" description="Pick a wider date range." />
      ) : (
        <DataTable
          columns={cycleColumns}
          data={cycles.data ?? []}
          isLoading={cycles.isPending}
          onRowClick={(cycle) => setSelected(cycle.id)}
        />
      )}
      {cycles.isError && <p className="text-sm text-destructive">{cycles.error.message}</p>}
      <DiscrepancyPanel from={from} to={to} />
      {selected !== null && <CycleDetailSheet cycleId={selected} onClose={() => setSelected(null)} />}
    </PageContainer>
  );
}
