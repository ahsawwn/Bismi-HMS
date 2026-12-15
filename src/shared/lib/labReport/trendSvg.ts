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

/** Result flag colours, shared by the Flag column and the range-bar marker. */
export const FLAG_COLORS = { low: "#1E40AF", high: "#B91C1C", normal: "#6B7280" };
/** A result past a panic value: darker and larger than an ordinary high/low. */
const CRITICAL_COLOR = "#7F1D1D";

interface RangeBarOptions {
  value: number;
  refMin?: number | null;
  refMax?: number | null;
  criticalLow?: number | null;
  criticalHigh?: number | null;
  /** The row's Flag column (`testFlag`); worked out from the range when absent. */
  flag?: keyof typeof FLAG_COLORS | null;
  /** Millimetres on paper. */
  width: number;
  height: number;
}

/** Same comparison as `is_critical` in `lab_results.rs`: strictly past either panic value. */
export function isCriticalValue(
  value: number,
  criticalLow?: number | null,
  criticalHigh?: number | null,
): boolean {
  return (criticalLow != null && value < criticalLow) || (criticalHigh != null && value > criticalHigh);
}

/**
 * Where the result sits against its reference range: gray track, green normal band, a marker
 * coloured like the Flag column. Every bound and the value are inside the scale, so the marker
 * never falls off an edge. Null without a reference bound to compare with.
 */
export function rangeBarSvg(options: RangeBarOptions): string | null {
  const { value, refMin, refMax, criticalLow, criticalHigh } = options;
  if (!Number.isFinite(value) || (refMin == null && refMax == null)) return null;
  const w = options.width * 10;
  const h = options.height * 10;
  const values = [value, refMin, refMax, criticalLow, criticalHigh].filter(
    (bound): bound is number => bound != null && Number.isFinite(bound),
  );
  const low = Math.min(...values);
  const span = Math.max(...values) - low || Math.abs(low) || 1;
  const radius = h * 0.3;
  const inset = radius * 1.6;
  const px = (v: number) => inset + ((w - 2 * inset) * (v - low + span * 0.08)) / (span * 1.16);
  const mid = h / 2;
  const track = h * 0.3;

  const parts = [
    `<rect x="0" y="${n(mid - track / 2)}" width="${w}" height="${n(track)}" rx="${n(track / 2)}" fill="#E5E7EB"/>`,
  ];
  const start = refMin == null ? 0 : px(refMin);
  const end = refMax == null ? w : px(refMax);
  parts.push(`<rect x="${n(start)}" y="${n(mid - track / 2)}" width="${n(Math.max(end - start, 2))}" height="${n(track)}" fill="#86EFAC"/>`);
  for (const bound of [criticalLow, criticalHigh]) {
    if (bound == null) continue;
    parts.push(`<rect x="${n(px(bound) - 2)}" y="${n(mid - track)}" width="4" height="${n(track * 2)}" fill="${FLAG_COLORS.high}"/>`);
  }
  const critical = isCriticalValue(value, criticalLow, criticalHigh);
  const flag =
    options.flag ??
    (refMin != null && value < refMin ? "low" : refMax != null && value > refMax ? "high" : "normal");
  const x = n(px(value));
  if (critical) {
    parts.push(`<circle cx="${x}" cy="${n(mid)}" r="${n(radius * 1.45)}" fill="${CRITICAL_COLOR}" stroke="#FFFFFF" stroke-width="3"/>`);
    parts.push(`<circle cx="${x}" cy="${n(mid)}" r="${n(radius * 0.5)}" fill="#FFFFFF"/>`);
  } else {
    parts.push(`<circle cx="${x}" cy="${n(mid)}" r="${n(radius)}" fill="${FLAG_COLORS[flag]}" stroke="#FFFFFF" stroke-width="2"/>`);
  }
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}">${parts.join("")}</svg>`;
}
