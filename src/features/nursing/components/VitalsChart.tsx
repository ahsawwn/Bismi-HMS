import { format } from "date-fns";
import { CartesianGrid, Legend, Line, LineChart, XAxis, YAxis } from "recharts";

import { ChartContainer, ChartTooltip, ChartTooltipContent } from "@/shared/components/ui/chart";
import { parseUtc, type Vitals } from "../schemas/nursingSchema";

const chartConfig = {
  pulseBpm: { label: "Pulse", color: "var(--chart-1)" },
  bpSystolic: { label: "Systolic", color: "var(--chart-4)" },
  bpDiastolic: { label: "Diastolic", color: "var(--chart-3)" },
  spo2: { label: "SpO₂", color: "var(--chart-2)" },
  temperatureC: { label: "Temp °C", color: "var(--chart-5)" },
};

/** Trend of the main readings, oldest on the left. Shown once there are more than 5 entries. */
export function VitalsChart({ vitals }: { vitals: Vitals[] }) {
  const points = [...vitals].reverse().map((entry) => ({
    time: format(parseUtc(entry.recordedAt), "dd MMM HH:mm"),
    pulseBpm: entry.pulseBpm,
    bpSystolic: entry.bpSystolic,
    bpDiastolic: entry.bpDiastolic,
    spo2: entry.spo2,
    temperatureC: entry.temperatureC,
  }));
  return (
    <ChartContainer config={chartConfig} className="h-64">
      <LineChart data={points} margin={{ left: 4, right: 4 }}>
        <CartesianGrid vertical={false} strokeDasharray="3 3" />
        <XAxis dataKey="time" tickLine={false} axisLine={false} fontSize={11} minTickGap={24} />
        <YAxis yAxisId="main" tickLine={false} axisLine={false} width={36} fontSize={11} />
        <YAxis yAxisId="temp" orientation="right" domain={[34, 42]} tickLine={false} axisLine={false} width={32} fontSize={11} />
        <ChartTooltip content={<ChartTooltipContent config={chartConfig} />} />
        <Legend wrapperStyle={{ fontSize: 12 }} />
        {(Object.keys(chartConfig) as (keyof typeof chartConfig)[]).map((key) => (
          <Line
            key={key}
            yAxisId={key === "temperatureC" ? "temp" : "main"}
            dataKey={key}
            name={chartConfig[key].label}
            stroke={chartConfig[key].color}
            strokeWidth={2}
            dot={{ r: 2 }}
            connectNulls
            isAnimationActive={false}
          />
        ))}
      </LineChart>
    </ChartContainer>
  );
}
