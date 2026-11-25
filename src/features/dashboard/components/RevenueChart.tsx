import { Bar, BarChart, CartesianGrid, XAxis, YAxis } from "recharts";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { ChartContainer, ChartTooltip, ChartTooltipContent } from "@/shared/components/ui/chart";
import { formatMoney } from "@/shared/lib/utils";
import type { DayPoint } from "../schemas/dashboardSchema";

const chartConfig = {
  revenuePaise: { label: "Revenue", color: "var(--chart-1)" },
};

export function RevenueChart({ data }: { data: DayPoint[] }) {
  const points = data.map((point) => ({
    date: point.date.slice(5),
    revenuePaise: point.revenuePaise,
    visits: point.visits,
  }));

  return (
    <Card>
      <CardHeader>
        <CardTitle>Revenue · last 7 days</CardTitle>
        <CardDescription>Daily collections from completed and open visits.</CardDescription>
      </CardHeader>
      <CardContent>
        <ChartContainer config={chartConfig} className="h-64">
          <BarChart data={points} margin={{ left: 4, right: 4 }}>
            <CartesianGrid vertical={false} strokeDasharray="3 3" />
            <XAxis dataKey="date" tickLine={false} axisLine={false} fontSize={11} />
            <YAxis
              tickLine={false}
              axisLine={false}
              width={54}
              fontSize={11}
              tickFormatter={(value: number) => `Rs ${Math.round(value / 100)}`}
            />
            <ChartTooltip
              content={
                <ChartTooltipContent
                  config={chartConfig}
                  formatValue={(value) => formatMoney(value)}
                />
              }
            />
            <Bar dataKey="revenuePaise" fill="var(--chart-1)" radius={4} isAnimationActive={false} />
          </BarChart>
        </ChartContainer>
      </CardContent>
    </Card>
  );
}
