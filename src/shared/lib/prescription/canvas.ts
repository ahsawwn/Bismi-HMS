import type { Font, Schema, Template } from "@pdfme/common";

import { textHeight } from "../labReport/measure";

type Overrides = { x?: number; y?: number; width?: number; height?: number };

/** Clearance between the last body row and the footer's topmost element. */
const FOOTER_GAP = 2;

/** Pages of placed elements, each cloned from a designer style sample (prescription, statement). */
export class RxCanvas {
  readonly pages: Schema[][] = [[]];
  readonly input: Record<string, string> = {};
  y = 0;
  readonly bottom: number;
  private readonly pageTop: number;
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
    // The always-on footer (footerRedFlagText, then validityFooter below it) is drawn per page,
    // not in the padding margin like the lab report's static page-number line - so the body must
    // stop clear of its topmost element, never run down to the page padding itself. A template
    // saved before footerRedFlagText existed has no such element to measure, so it keeps the old
    // padding-only bottom.
    const footer = this.styles.get("footerRedFlagText");
    this.bottom = footer ? footer.position.y - FOOTER_GAP : base.height - base.padding[2];
    this.pageTop = continued.position.y + continued.height + 3;
  }

  has(name: string): boolean {
    return this.styles.has(name);
  }

  style(name: string): Schema {
    const style = this.styles.get(name);
    if (!style) throw new Error(`The template has no "${name}" element`);
    return style;
  }

  /** Values travel as inputs: pdfme evaluates {braces} inside read-only content. */
  draw(name: string, value: string, overrides: Overrides = {}, page = this.pages.length - 1): void {
    if (!this.has(name)) return;
    const { x, y, ...rest } = overrides;
    const base = this.style(name);
    const key = `${name}_${(this.counter += 1)}`;
    this.pages[page].push({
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

  newPage(): void {
    const from = this.pages.length;
    this.pages.push([]);
    this.draw("continuedLabel", `Continued from page ${from}`);
    this.y = this.pageTop;
  }

  /** Wrapped height of a value in a sample's box, never below the sample's height. */
  async heightOf(name: string, value: string): Promise<number> {
    const style = this.style(name);
    const measured = await textHeight(style, value, this.font, this.cache);
    return Math.max(style.height, measured);
  }
}
