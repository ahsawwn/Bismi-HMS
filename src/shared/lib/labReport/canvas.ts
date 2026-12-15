import type { Font, Schema, Template } from "@pdfme/common";

import { textHeight, textWidth } from "./measure";

type Overrides = {
  x?: number;
  y?: number;
  width?: number;
  height?: number;
  fontColor?: string;
  /** Rectangle fill and border. */
  color?: string;
  borderColor?: string;
  fontSize?: number;
  alignment?: string;
  verticalAlignment?: string;
  readOnly?: boolean;
};

/** The last page's closing block; body rows stop above the highest of these. */
const SIGNATURE = [
  "signatureLine", "signatureName", "signatureTitle", "signaturePmdc",
  "labQrCode", "accreditationLine", "footerExtra",
];

/** Collects pages of placed elements, cloning their look from the designer template. */
export class ReportCanvas {
  readonly pages: Schema[][] = [[]];
  readonly input: Record<string, string> = {};
  readonly signatureTop: number;
  y: number;
  private readonly bottom: number;
  private readonly pageTop: number;
  private readonly firstBodyY: number;
  private readonly styles: Map<string, Schema>;
  private readonly cache = new Map<string | number, unknown>();
  private counter = 0;

  constructor(
    template: Template,
    private readonly font: Font,
  ) {
    this.styles = new Map(template.schemas.flat().map((schema) => [schema.name, schema]));
    const base = template.basePdf as { height: number; padding: number[] };
    const continued = this.style("continuedLabel");
    this.bottom = base.height - base.padding[2];
    this.pageTop = continued.position.y + continued.height + 2;
    this.firstBodyY = this.style("categoryBand").position.y;
    this.signatureTop = Math.min(
      this.bottom,
      ...SIGNATURE.map((name) => this.styles.get(name)?.position.y ?? this.bottom),
    );
    this.y = this.firstBodyY;
  }

  has(name: string): boolean {
    return this.styles.has(name);
  }

  style(name: string): Schema {
    const style = this.styles.get(name);
    if (!style) throw new Error(`The lab report template has no "${name}" element`);
    return style;
  }

  /** Values travel as inputs: pdfme evaluates {braces} inside read-only content. */
  draw(name: string, value: string, overrides: Overrides = {}): void {
    if (!this.has(name)) return;
    const { x, y, ...rest } = overrides;
    const base = this.style(name);
    const key = `${name}_${(this.counter += 1)}`;
    this.pages[this.pages.length - 1].push({
      ...base,
      readOnly: false,
      ...rest,
      name: key,
      position: { x: x ?? base.position.x, y: y ?? base.position.y },
    });
    this.input[key] = value;
  }

  fits(height: number): boolean {
    return this.y + height <= this.bottom + 0.01;
  }

  get atPageTop(): boolean {
    return this.y <= (this.pages.length === 1 ? this.firstBodyY : this.pageTop) + 0.01;
  }

  get freshHeight(): number {
    return this.bottom - this.pageTop;
  }

  newPage(): void {
    const from = this.pages.length;
    this.pages.push([]);
    this.y = this.pageTop;
    const { position, height, width } = this.style("continuedLabel");
    this.draw("continuedLabel", `Continued from page ${from}`);
    this.draw("headRule", "", { y: position.y + height + 0.3, width });
  }

  textHeight(name: string, value: string, width?: number): Promise<number> {
    return textHeight(this.style(name), value, this.font, this.cache, width);
  }

  textWidth(name: string, value: string): Promise<number> {
    return textWidth(this.style(name), value, this.font, this.cache);
  }
}
