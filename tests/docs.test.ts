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
});
