import type { ReportCanvas } from "./canvas";
import type { ReportCategory, ReportGroup } from "./group";
import { drawRow, measureRow, type RowContext } from "./row";

const COLUMNS = ["Test", "Result", "Unit", "Ref", "Flag", "Range", "Trend"];
export const CATEGORY_GAP = 6;
const PROFILE_GAP = 3;
const RULE_GAP = 0.5;

export function drawBand(canvas: ReportCanvas, title: string, continued = false): void {
  const suffix = continued ? " (continued)" : "";
  canvas.draw("categoryBand", "", { y: canvas.y });
  canvas.draw("categoryTitle", title.toUpperCase() + suffix, { y: canvas.y });
  canvas.y += canvas.style("categoryBand").height;
}

function headHeight(canvas: ReportCanvas, group: ReportGroup): number {
  const profile = group.profile ? canvas.style("profileName").height : 0;
  return profile + canvas.style("headTest").height + RULE_GAP;
}

async function drawGroupHead(canvas: ReportCanvas, group: ReportGroup): Promise<void> {
  if (group.profile) {
    // "CBC Profile" prints as "CBC (Profile)", not "CBC Profile (Profile)".
    const name = group.profile.replace(/\s+profile$/i, "");
    const { position, height } = canvas.style("profileName");
    const x = position.x + (await canvas.textWidth("profileName", name)) + 1;
    canvas.draw("profileName", name, { y: canvas.y });
    canvas.draw("profileSuffix", "(Profile)", { x, y: canvas.y });
    canvas.y += height;
  }
  for (const column of COLUMNS) {
    const name = `head${column}`;
    if (canvas.has(name)) canvas.draw(name, String(canvas.style(name).content ?? ""), { y: canvas.y });
  }
  canvas.y += canvas.style("headTest").height;
  canvas.draw("headRule", "", { y: canvas.y });
  canvas.y += RULE_GAP;
}

/** Kept whole when it fits on a page; otherwise split between test rows. */
export async function drawCategory(
  canvas: ReportCanvas,
  category: ReportCategory,
  context: RowContext,
): Promise<void> {
  const groups = await Promise.all(
    category.groups.map(async (group) => ({
      group,
      head: headHeight(canvas, group),
      rows: await Promise.all(group.tests.map((test) => measureRow(canvas, test))),
    })),
  );
  const band = canvas.style("categoryBand").height;
  const total = groups.reduce(
    (sum, { head, rows }) => rows.reduce((height, row) => height + row.height, sum + head),
    band + PROFILE_GAP * (groups.length - 1),
  );
  if (!canvas.atPageTop) {
    canvas.y += CATEGORY_GAP;
    const opening = band + groups[0].head + groups[0].rows[0].height;
    if (!canvas.fits(total <= canvas.freshHeight ? total : opening)) canvas.newPage();
  }

  drawBand(canvas, category.name);
  for (const [index, { group, head, rows }] of groups.entries()) {
    if (index > 0) {
      canvas.y += PROFILE_GAP;
      if (!canvas.fits(head + rows[0].height)) {
        canvas.newPage();
        drawBand(canvas, category.name, true);
      }
    }
    await drawGroupHead(canvas, group);
    for (const row of rows) {
      if (!canvas.fits(row.height)) {
        canvas.newPage();
        drawBand(canvas, category.name, true);
        await drawGroupHead(canvas, group);
      }
      await drawRow(canvas, row, context);
    }
  }
}
