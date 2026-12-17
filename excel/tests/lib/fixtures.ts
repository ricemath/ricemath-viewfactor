import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
export function numbers(field: string): number[] {
  if (field === "-") return [];
  return field.split(",").map((hex): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
export function fixtures(): Map<string, Record<string, string>> {
  const rows = new Map<string, Record<string, string>>();
  const bases =
    "annulus_pairs coaxial_cylinders element_disk_offset element_offset gray_exchange gray_network perp_offset sphere_offset unequal_tubes".split(
      " ",
    );
  for (const base of ["values", "cones", ...bases]) {
    // cones.tsv has value rows only: no error column and no separate f32 file.
    for (const suffix of base === "cones" ? [""] : ["", "_f32"]) {
      const file = base + suffix;
      const folder = base === "values" || base === "cones" ? "fixtures" : "data";
      const lines = readFileSync(
        new URL(`../../../tests/${folder}/${file}.tsv`, import.meta.url),
        "utf8",
      ).split(/\r?\n/);
      let columns: string[] | undefined;
      for (const [index, line] of lines.entries()) {
        if (!line || line.startsWith("#")) continue;
        const fields = line.split("\t");
        if (!columns) {
          columns = fields;
          continue;
        }
        const pairs = columns.map((key, i): [string, string] => [key, fields[i] ?? ""]);
        rows.set(`${file}:${String(index + 1)}`, { error: "-", ...Object.fromEntries(pairs) });
      }
    }
  }
  return rows;
}
export function results(path: string): string[][] {
  const lines = readFileSync(path, "utf8").trim().split(/\r?\n/);
  const end = lines.pop();
  const rows = lines.map((line): string[] => line.split("\t"));
  assert.equal(end, `END ${String(rows.length)}`);
  assert.ok(rows.every((row): boolean => row.length === 8 && row[0] === "R"));
  return rows.filter((row): boolean => row[1] === "f64");
}
