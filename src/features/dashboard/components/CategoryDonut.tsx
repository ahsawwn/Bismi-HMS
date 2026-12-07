import { Cell, Pie, PieChart } from "recharts";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { ChartContainer, ChartTooltip, ChartTooltipContent } from "@/shared/components/ui/chart";
import { formatMoney } from "@/shared/lib/utils";
import type { CategoryPoint } from "../schemas/dashboardSchema";

const colors = [
  "var(--chart-1)",
  "var(--chart-2)",
  "var(--chart-3)",
  "var(--chart-4)",
  "var(--chart-5)",
];

const labels: Record<string, string> = {
  doctor_fee: "Doctor fee",
  lab: "Lab",
  pharmacy: "Pharmacy",
  other: "Other",
  surgery: "Surgery",
  ot_charges: "OT charges",
  anesthesia: "Anesthesia",
};

export function CategoryDonut({ data }: { data: CategoryPoint[] }) {
  const config = Object.fromEntries(
    data.map((point, index) => [
      `slice_${index}`,
      { label: labels[point.category] ?? point.category, color: colors[index % colors.length] },
    ])
  );
  const points = data.map((point, index) => ({
    name: labels[point.category] ?? point.category,
    value: point.amountPaise,
    fill: colors[index % colors.length],
    dataKey: `slice_${index}`,
  }));

  return (
    <Card>
      <CardHeader>
        <CardTitle>Charge mix · today</CardTitle>
        <CardDescription>Revenue split by charge category.</CardDescription>
      </CardHeader>
      <CardContent>
        {points.length === 0 ? (
          <p className="py-16 text-center text-sm text-muted-foreground">No charges recorded today.</p>
        ) : (
          <div className="flex flex-wrap items-center gap-4">
            <ChartContainer config={config} className="size-44 shrink-0">
              <PieChart>
                <Pie
                  data={points}
                  dataKey="value"
                  nameKey="name"
                  innerRadius={45}
                  outerRadius={70}
                  paddingAngle={2}
                  isAnimationActive={false}
                >
                  {points.map((point) => (
                    <Cell key={point.dataKey} fill={point.fill} />
                  ))}
                </Pie>
                <ChartTooltip
                  content={<ChartTooltipContent config={config} formatValue={(v) => formatMoney(v)} />}
                />
              </PieChart>
            </ChartContainer>
            <ul className="min-w-40 flex-1 space-y-2 text-sm">
              {data.map((point, index) => (
                <li key={point.category} className="flex items-center gap-2">
                  <span
                    className="size-2.5 rounded-full"
                    style={{ background: colors[index % colors.length] }}
                  />
                  <span className="text-muted-foreground">
                    {labels[point.category] ?? point.category}
                  </span>
                  <span className="ml-auto font-medium tabular-nums">
                    {formatMoney(point.amountPaise)}
                  </span>
                </li>
              ))}
            </ul>
          </div>
        )}
      </CardContent>
    </Card>
  );
}
