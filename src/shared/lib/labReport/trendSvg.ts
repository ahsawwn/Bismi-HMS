import { reportDate } from "./data";

interface TrendOptions {
  points: { date: string; value: number }[];
  refMin?: number | null;
  refMax?: number | null;
  /** Millimetres on paper. */
  width: number;
  height: number;
  /** Table sparkline: line and points only. */
  compact?: boolean;
}

const ENTITIES: Record<string, string> = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" };
const escapeXml = (value: string) => value.replace(/[&<>"]/g, (c) => ENTITIES[c]);
const n = (value: number) => value.toFixed(1);

function label(x: number, y: number, anchor: string, value: string): string {
  return `<text x="${n(x)}" y="${n(y)}" font-family="SourceSans" font-size="28" fill="#6B7280" text-anchor="${anchor}">${escapeXml(value)}</text>`;
}

/** Trend line over a flat reference band; 10 SVG units per millimetre. */
export function labTrendSvg(options: TrendOptions): string {
  const { points, refMin, refMax, compact } = options;
  const w = options.width * 10;
  const h = options.height * 10;
  const pad = compact
    ? { left: 8, right: 8, top: 9, bottom: 9 }
    : { left: 90, right: 40, top: 40, bottom: 60 };
  const bounds = [refMin, refMax].filter((bound) => bound != null);
  const values = [...points.map((point) => point.value), ...bounds];
  const low = Math.min(...values);
  const span = Math.max(...values) - low || Math.abs(low) || 1;
  const px = (i: number) => pad.left + ((w - pad.left - pad.right) * i) / Math.max(1, points.length - 1);
  const py = (v: number) =>
    pad.top + (h - pad.top - pad.bottom) * (1 - (v - low + span * 0.08) / (span * 1.16));

  const parts: string[] = [];
  if (bounds.length > 0) {
    const top = refMax == null ? pad.top : py(refMax);
    const bottom = refMin == null ? h - pad.bottom : py(refMin);
    parts.push(
      `<rect x="${pad.left}" y="${n(top)}" width="${w - pad.left - pad.right}" height="${n(bottom - top)}" fill="#E5E7EB"/>`,
    );
  }
  if (!compact) {
    bounds.forEach((bound) => parts.push(label(pad.left - 12, py(bound) + 9, "end", String(bound))));
  }
  const path = points.map((p, i) => `${i ? "L" : "M"}${n(px(i))} ${n(py(p.value))}`).join(" ");
  parts.push(`<path d="${path}" fill="none" stroke="#374151" stroke-width="${compact ? 3 : 5}"/>`);

  points.forEach((point, i) => {
    const last = i === points.length - 1;
    const radius = (compact ? 3 : 8) + (last ? 2 : 0);
    parts.push(`<circle cx="${n(px(i))}" cy="${n(py(point.value))}" r="${radius}" fill="#111827"/>`);
    if (compact) return;
    const anchor = i === 0 ? "start" : last ? "end" : "middle";
    if (points.length <= 6 || i === 0 || last) {
      parts.push(label(px(i), py(point.value) - 18, anchor, String(point.value)));
    }
    if (i === 0 || last) parts.push(label(px(i), h - 14, anchor, reportDate(point.date)));
  });
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}">${parts.join("")}</svg>`;
}
