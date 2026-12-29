import { describe, expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const DOCS_DIR = join("docs", "content", "docs");
const BASE_PATH = "/toml-fmt/";

function listDocFiles(dir: string): string[] {
  const files: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const fullPath = join(dir, entry.name);
    if (entry.isDirectory()) {
      files.push(...listDocFiles(fullPath));
    } else if (entry.name.endsWith(".md") || entry.name.endsWith(".mdx")) {
      files.push(fullPath);
    }
  }
  return files.toSorted();
}

function parseFrontmatter(content: string): Record<string, string> {
  const match = content.match(/^---\r?\n([\s\S]*?)\r?\n---/);
  if (!match) {
    return {};
  }
  const fields: Record<string, string> = {};
  for (const line of match[1].split(/\r?\n/)) {
    const kv = line.match(/^([A-Za-z0-9_-]+):\s*(.+)$/);
    if (kv) {
      fields[kv[1]] = kv[2].trim();
    }
  }
  return fields;
}

function extractBody(content: string): string {
  return content.replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n?/, "");
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function schemaDefaults(schema: unknown, prefix = ""): Record<string, string> {
  const defaults: Record<string, string> = {};
  if (!isRecord(schema) || !isRecord(schema.properties)) return defaults;
  for (const [key, child] of Object.entries(schema.properties)) {
    const name = prefix ? prefix + "." + key : key;
    if (!isRecord(child)) continue;
    if (isRecord(child.properties)) {
      if (name === "default") continue;
      Object.assign(defaults, schemaDefaults(child, name));
    } else if (name !== "sort.array_of_tables" && name !== "override") {
      const serialized =
        "default" in child ? JSON.stringify(child.default) : undefined;
      defaults[name] = serialized ?? "unset";
    }
  }
  return defaults;
}

function splitTableRow(line: string): string[] {
  return line
    .trim()
    .replace(/^\|/, "")
    .replace(/\|$/, "")
    .split("|")
    .map((cell) => cell.trim());
}

function documentedConfigDefaults(
  file: string,
  keyHeader: string
): Record<string, string> {
  const lines = readFileSync(file, "utf8").split(/\r?\n/);
  const defaults: Record<string, string> = {};
  for (let i = 0; i + 1 < lines.length; i += 1) {
    if (!lines[i].trim().startsWith("|")) continue;
    const headers = splitTableRow(lines[i]);
    const keyIndex = headers.indexOf(keyHeader);
    const defaultIndex = headers.indexOf("Default");
    if (keyIndex === -1 || defaultIndex === -1) continue;
    if (!/^\s*\|[\s:|-]+\|\s*$/.test(lines[i + 1])) continue;
    let row = i + 2;
    while (row < lines.length && lines[row].trim().startsWith("|")) {
      const cells = splitTableRow(lines[row]);
      const key = cells[keyIndex]?.replace(/`/g, "");
      const rawDefault = cells[defaultIndex]?.replace(/`/g, "");
      if (key && rawDefault) {
        defaults[key] = rawDefault;
      }
      row += 1;
    }
    i = row - 1;
  }
  return defaults;
}

describe("Starlight docs", () => {
  test("every sidebar slug in astro.config.mjs maps to a doc file", () => {
    const config = readFileSync("astro.config.mjs", "utf8");
    const slugs = [...config.matchAll(/slug:\s*"([^"]+)"/g)].map((m) => m[1]);
    expect(slugs.length).toBeGreaterThan(0);

    for (const slug of slugs) {
      const md = join(DOCS_DIR, slug + ".md");
      const mdx = join(DOCS_DIR, slug + ".mdx");
      expect(
        existsSync(md) || existsSync(mdx),
        "Missing doc for slug: " + slug
      ).toBe(true);
    }
  });

  test("all docs have title and description frontmatter", () => {
    const files = listDocFiles(DOCS_DIR);
    expect(files.length).toBeGreaterThan(0);

    for (const file of files) {
      const fm = parseFrontmatter(readFileSync(file, "utf8"));
      expect(fm.title, "Missing title in " + file).toBeTruthy();
      expect(fm.description, "Missing description in " + file).toBeTruthy();
    }
  });

  test("root-relative links include the Starlight base path", () => {
    for (const file of listDocFiles(DOCS_DIR)) {
      const body = extractBody(readFileSync(file, "utf8"));
      const withoutFences = body.replace(/\x60{3}[\s\S]*?\x60{3}/g, "");
      for (const match of withoutFences.matchAll(/\]\((\/[^)]+)\)/g)) {
        const href = match[1];
        expect(
          href.startsWith(BASE_PATH),
          "Link " + href + " in " + file + " must start with " + BASE_PATH
        ).toBe(true);
      }
    }
  });

  test("getting-started version matches Cargo.toml", () => {
    const cargo = readFileSync("Cargo.toml", "utf8");
    const version = cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
    expect(version).toBeTruthy();

    const tutorial = readFileSync(
      join(DOCS_DIR, "tutorials", "getting-started.md"),
      "utf8"
    );
    expect(tutorial).toContain(`toml-fmt ${version}`);
  });

  test("documented config defaults match the JSON schema", () => {
    const expected = schemaDefaults(
      JSON.parse(readFileSync(join("docs", "public", "schema.json"), "utf8"))
    );
    expect(Object.keys(expected).length).toBeGreaterThan(0);

    for (const [file, keyHeader] of [
      ["README.md", "Config key"],
      [join(DOCS_DIR, "reference", "configuration.md"), "Key"]
    ]) {
      expect(documentedConfigDefaults(file, keyHeader), file).toEqual(expected);
    }
  });

  test("documented boolean CLI flags match the CLI options", () => {
    const main = readFileSync(join("src", "main.rs"), "utf8");
    const cliStart = main.indexOf("struct Cli {");
    const cliEnd = main.indexOf("impl Cli {");
    expect(cliStart).toBeGreaterThanOrEqual(0);
    expect(cliEnd).toBeGreaterThan(cliStart);

    const sourceFlags = [
      ...main
        .slice(cliStart, cliEnd)
        .matchAll(/^\s+([a-z0-9_]+): Option<bool>,/gm)
    ]
      .map((match) => "--" + match[1].replaceAll("_", "-"))
      .toSorted();

    const cliDoc = readFileSync(join(DOCS_DIR, "reference", "cli.md"), "utf8");
    const documentedFlags = [...cliDoc.matchAll(/`(--[a-z0-9-]+)\[=<BOOL>\]`/g)]
      .map((match) => match[1])
      .toSorted();

    expect(sourceFlags.length).toBeGreaterThan(0);
    expect(documentedFlags).toEqual(sourceFlags);
  });

  test("workflow names referenced in docs match the workflow definitions", () => {
    const workflowDir = join(".github", "workflows");
    const workflowFiles = readdirSync(workflowDir).filter((file) =>
      file.endsWith(".yml")
    );
    const workflowNames = new Set<string>();
    for (const file of workflowFiles) {
      const content = readFileSync(join(workflowDir, file), "utf8");
      const name = content.match(/^name:\s*(.+?)\s*$/m)?.[1];
      expect(name, "Missing workflow name in " + file).toBeTruthy();
      workflowNames.add(name!);
    }

    for (const file of [
      "CONTRIBUTING.md",
      join(".config", "capa", "rules", "rust-cli-release.md")
    ]) {
      const content = readFileSync(file, "utf8");
      for (const match of content.matchAll(
        /\*\*([A-Z][A-Za-z0-9]*(?: [A-Z][A-Za-z0-9]*)+)\*\*/g
      )) {
        expect(
          workflowNames.has(match[1]),
          "Unknown workflow " + match[1] + " in " + file
        ).toBe(true);
      }
      for (const match of content.matchAll(/`([a-z0-9-]+\.yml)`/g)) {
        expect(
          workflowFiles.includes(match[1]),
          "Unknown workflow file " + match[1] + " in " + file
        ).toBe(true);
      }
    }
  });
});
