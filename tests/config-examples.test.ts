import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const DOCS_DIR = join("docs", "content", "docs");
const EXAMPLES_DIR = join(DOCS_DIR, "reference", "configuration-examples");
const INDEX = join(DOCS_DIR, "reference", "configuration-examples.md");
const CONFIG_REF = join(DOCS_DIR, "reference", "configuration.md");
const BIN = resolve("target", "debug", "toml-fmt");

const CHECKLIST: {
  key: string;
  slug: string;
  kind: "bool" | "enum" | "int" | "other";
}[] = [
  { key: "toml_version", slug: "toml-version", kind: "enum" },
  { key: "indent_style", slug: "indent-style", kind: "enum" },
  { key: "indent_size", slug: "indent-size", kind: "int" },
  { key: "tab_width", slug: "tab-width", kind: "int" },
  { key: "max_line_length", slug: "max-line-length", kind: "int" },
  { key: "respect_editorconfig", slug: "respect-editorconfig", kind: "bool" },
  { key: "end_of_line", slug: "end-of-line", kind: "enum" },
  { key: "insert_final_newline", slug: "insert-final-newline", kind: "bool" },
  {
    key: "trim_trailing_whitespace",
    slug: "trim-trailing-whitespace",
    kind: "bool"
  },
  { key: "array_trailing_comma", slug: "array-trailing-comma", kind: "bool" },
  { key: "table_blank_lines", slug: "table-blank-lines", kind: "int" },
  { key: "allowed_blank_lines", slug: "allowed-blank-lines", kind: "int" },
  { key: "align_entries", slug: "align-entries", kind: "bool" },
  { key: "align_comments", slug: "align-comments", kind: "bool" },
  { key: "ignore_files", slug: "ignore-files", kind: "other" },
  { key: "sort.keys", slug: "sort-keys", kind: "bool" },
  { key: "sort.tables", slug: "sort-tables", kind: "bool" },
  { key: "sort.arrays", slug: "sort-arrays", kind: "bool" },
  { key: "sort.inline_tables", slug: "sort-inline-tables", kind: "bool" },
  { key: "sort.method", slug: "sort-method", kind: "enum" },
  { key: "sort.table_keys_order", slug: "sort-table-keys-order", kind: "enum" },
  { key: "path", slug: "sort-array-of-tables-path", kind: "other" },
  { key: "by", slug: "sort-array-of-tables-by", kind: "other" },
  { key: "order", slug: "sort-array-of-tables-order", kind: "enum" },
  { key: "method", slug: "sort-array-of-tables-method", kind: "enum" },
  { key: "expand.table_depth", slug: "expand-table-depth", kind: "int" },
  { key: "expand.inline_tables", slug: "expand-inline-tables", kind: "bool" },
  {
    key: "expand.empty_inline_tables",
    slug: "expand-empty-inline-tables",
    kind: "bool"
  },
  {
    key: "expand.nested_inline_tables",
    slug: "expand-nested-inline-tables",
    kind: "bool"
  },
  {
    key: "expand.explicit_inline_tables",
    slug: "expand-explicit-inline-tables",
    kind: "bool"
  },
  { key: "collapse.table_depth", slug: "collapse-table-depth", kind: "int" },
  {
    key: "collapse.arrays_of_tables",
    slug: "collapse-arrays-of-tables",
    kind: "bool"
  },
  { key: "collapse.empty_tables", slug: "collapse-empty-tables", kind: "bool" },
  {
    key: "collapse.skip_on_max_line_length",
    slug: "collapse-skip-on-max-line-length",
    kind: "bool"
  },
  {
    key: "collapse.commented_only_tables",
    slug: "collapse-commented-only-tables",
    kind: "bool"
  },
  { key: "expand.tables", slug: "expand-tables", kind: "other" },
  { key: "collapse.tables", slug: "collapse-tables", kind: "other" },
  { key: "quote.keys", slug: "quote-keys", kind: "enum" },
  { key: "quote.style", slug: "quote-style", kind: "enum" }
];

const NON_VISUAL = new Set([
  "toml-version",
  "respect-editorconfig",
  "ignore-files"
]);

const DEPRECATED_SORT = [
  "sort_keys",
  "sort_tables",
  "sort_arrays",
  "sort_inline_tables",
  "sort_method"
];

type Fence = { lang: string; info: string; body: string; index: number };

function ensureBinary(): void {
  // CI runners can be slow; avoid rebuilding when the binary already exists.
  if (existsSync(BIN)) return;
  const built = spawnSync("cargo", ["build", "--locked", "--quiet"], {
    encoding: "utf8"
  });
  expect(built.status, built.stderr).toBe(0);
  expect(existsSync(BIN)).toBe(true);
}

function parseFences(markdown: string): Fence[] {
  const fences: Fence[] = [];
  const re = /^```([^\n`]*)\n([\s\S]*?)^```$/gm;
  let match: RegExpExecArray | null;
  while ((match = re.exec(markdown))) {
    const info = match[1].trim();
    const lang = info.split(/\s+/, 1)[0] ?? "";
    fences.push({
      lang,
      info,
      body: match[2],
      index: match.index
    });
  }
  return fences;
}

function nearestCommand(markdown: string, before: number): string | undefined {
  const fences = parseFences(markdown).filter(
    (fence) => fence.lang === "sh" && fence.index < before
  );
  return fences.at(-1)?.body.trim();
}

function filenameFromCommand(command: string | undefined): string {
  if (!command) return "example.toml";
  const parts = command.trim().split(/\s+/);
  return parts.at(-1) ?? "example.toml";
}

function extraFiles(markdown: string): Record<string, string> {
  const files: Record<string, string> = {};
  for (const fence of parseFences(markdown)) {
    const named = fence.info.match(/^(toml|ini|text)\s+(\S+)$/);
    if (named) files[named[2]] = fence.body;
  }
  return files;
}

function runExample(opts: {
  config: string;
  input: string;
  filename: string;
  command?: string;
  files?: Record<string, string>;
  editorconfig?: string;
  crlfInput?: boolean;
}): { status: number | null; stdout: string; stderr: string } {
  const dir = mkdtempSync(join(tmpdir(), "toml-fmt-examples-"));
  const xdg = join(dir, "xdg");
  mkdirSync(xdg);
  try {
    writeFileSync(join(dir, "toml-fmt.toml"), opts.config);
    if (opts.editorconfig) {
      writeFileSync(join(dir, ".editorconfig"), opts.editorconfig);
    }
    for (const [name, body] of Object.entries(opts.files ?? {})) {
      writeFileSync(join(dir, name), body);
    }
    const input = opts.crlfInput
      ? opts.input.replace(/\n/g, "\r\n")
      : opts.input;
    writeFileSync(join(dir, opts.filename), input);
    const args = opts.command
      ? opts.command.replace(/^toml-fmt\s+/, "").split(/\s+/)
      : ["--config", "toml-fmt.toml", opts.filename];
    const result = spawnSync(BIN, args, {
      cwd: dir,
      encoding: "buffer",
      env: {
        ...process.env,
        HOME: xdg,
        XDG_CONFIG_HOME: xdg
      }
    });
    if (result.error) throw result.error;
    return {
      status: result.status,
      stdout: result.stdout.toString("utf8"),
      stderr: result.stderr.toString("utf8")
    };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function visualTriples(markdown: string): {
  config: string;
  before: string;
  after: string;
  command?: string;
  crlfInput: boolean;
}[] {
  const fences = parseFences(markdown).filter((fence) => fence.lang === "toml");
  const triples = [];
  for (let i = 0; i + 2 < fences.length; i += 3) {
    const config = fences[i];
    const before = fences[i + 1];
    const after = fences[i + 2];
    const section = markdown.slice(config.index, after.index);
    triples.push({
      config: config.body,
      before: before.body,
      after: after.body,
      command: nearestCommand(markdown, config.index),
      crlfInput: /Input line endings:\s*CRLF/.test(section)
    });
  }
  return triples;
}

function stdoutMatchesAfter(
  stdout: string,
  after: string,
  config: string
): void {
  if (stdout === after) return;
  const wantsCrlf =
    /end_of_line\s*=\s*"crlf"/.test(config) || stdout.includes("\r\n");
  if (wantsCrlf) {
    expect(stdout.includes("\r\n")).toBe(true);
    expect(stdout.replace(/\r\n/g, "\n")).toBe(after);
    return;
  }
  if (
    /insert_final_newline\s*=\s*false/.test(config) &&
    !stdout.endsWith("\n") &&
    after.endsWith("\n")
  ) {
    expect(stdout + "\n").toBe(after);
    return;
  }
  expect(stdout).toBe(after);
}

describe("configuration examples gallery", () => {
  test("index and one page per checklist key exist", () => {
    expect(existsSync(INDEX), "missing configuration examples index").toBe(
      true
    );
    for (const item of CHECKLIST) {
      const path = join(EXAMPLES_DIR, item.slug + ".md");
      expect(existsSync(path), "missing example page for " + item.key).toBe(
        true
      );
    }
    const files = existsSync(EXAMPLES_DIR)
      ? readdirSync(EXAMPLES_DIR).filter((name) => name.endsWith(".md"))
      : [];
    expect(files.toSorted()).toEqual(
      CHECKLIST.map((item) => item.slug + ".md").toSorted()
    );
    for (const alias of DEPRECATED_SORT) {
      expect(files.includes(alias + ".md")).toBe(false);
    }
  });

  test("index explains default shorthand and File Override precedence", () => {
    const index = readFileSync(INDEX, "utf8");
    expect(index).toContain("[default]");
    expect(index).toContain("[override.");
    expect(index.toLowerCase()).toContain("precedence");
    expect(visualTriples(index).length).toBe(0);
  });

  test("configuration reference links the index and each checklist key", () => {
    const ref = readFileSync(CONFIG_REF, "utf8");
    expect(ref).toContain("/toml-fmt/reference/configuration-examples/");
    for (const item of CHECKLIST) {
      if (
        item.key === "path" ||
        item.key === "by" ||
        item.key === "order" ||
        item.key === "method"
      ) {
        expect(ref).toContain(
          "/toml-fmt/reference/configuration-examples/" + item.slug + "/"
        );
        continue;
      }
      expect(ref).toContain(
        "[`" +
          item.key +
          "`](/toml-fmt/reference/configuration-examples/" +
          item.slug +
          "/)"
      );
    }
  });

  test("nested sort pages mention deprecated aliases", () => {
    const aliases: Record<string, string> = {
      "sort-keys": "sort_keys",
      "sort-tables": "sort_tables",
      "sort-arrays": "sort_arrays",
      "sort-inline-tables": "sort_inline_tables",
      "sort-method": "sort_method"
    };
    for (const [slug, alias] of Object.entries(aliases)) {
      const page = readFileSync(join(EXAMPLES_DIR, slug + ".md"), "utf8");
      expect(page).toContain(alias);
    }
  });

  test("boolean, enum, and integer pages meet example counts", () => {
    for (const item of CHECKLIST) {
      if (NON_VISUAL.has(item.slug)) continue;
      const page = readFileSync(join(EXAMPLES_DIR, item.slug + ".md"), "utf8");
      const count = visualTriples(page).length;
      if (item.kind === "bool")
        expect(count, item.slug).toBeGreaterThanOrEqual(2);
      if (item.kind === "enum")
        expect(count, item.slug).toBeGreaterThanOrEqual(3);
      if (item.kind === "int")
        expect(count, item.slug).toBeGreaterThanOrEqual(3);
    }
  });

  test("Before/After pages pin respect_editorconfig = false", () => {
    for (const item of CHECKLIST) {
      if (NON_VISUAL.has(item.slug)) continue;
      const page = readFileSync(join(EXAMPLES_DIR, item.slug + ".md"), "utf8");
      expect(page, item.slug).toContain("**Before**");
      expect(page, item.slug).toContain("**After**");
      for (const triple of visualTriples(page)) {
        expect(triple.config, item.slug).toContain(
          "respect_editorconfig = false"
        );
      }
    }
  });

  test("non-visual pages document command, environment, exit code, and stdout", () => {
    for (const slug of NON_VISUAL) {
      const page = readFileSync(join(EXAMPLES_DIR, slug + ".md"), "utf8");
      expect(page).toMatch(/```sh\n/);
      expect(page).toMatch(/Exit code:/);
      expect(page.toLowerCase()).toContain("stdout");
    }
  });

  test(
    "gallery examples match toml-fmt output",
    () => {
      ensureBinary();
      for (const item of CHECKLIST) {
        const page = readFileSync(
          join(EXAMPLES_DIR, item.slug + ".md"),
          "utf8"
        );
        if (NON_VISUAL.has(item.slug)) {
          const sections = page.split(/^## /m).slice(1);
          expect(sections.length, item.slug).toBeGreaterThan(0);
          for (const section of sections) {
            const fences = parseFences(section);
            const command = fences
              .find((fence) => fence.lang === "sh")
              ?.body.trim();
            expect(command, item.slug).toBeTruthy();
            const config =
              fences.find(
                (fence) => fence.lang === "toml" && !fence.info.includes(" ")
              )?.body ?? "respect_editorconfig = false\n";
            const stdout =
              fences.find(
                (fence) =>
                  (fence.lang === "toml" || fence.lang === "text") &&
                  fence.info.includes("stdout")
              )?.body ?? "";
            const exit = Number(section.match(/Exit code:\s*`?(\d+)`?/)?.[1]);
            const files = extraFiles(section);
            const filename = filenameFromCommand(command);
            const result = runExample({
              config,
              input: files[filename] ?? "",
              filename,
              command,
              files,
              editorconfig: files[".editorconfig"]
            });
            expect(
              result.status,
              item.slug + " " + command + "\n" + result.stderr
            ).toBe(exit);
            const expected = stdout === "\n" ? "" : stdout;
            expect(result.stdout, item.slug + " stdout").toBe(expected);
          }
          continue;
        }

        const triples = visualTriples(page);
        expect(triples.length, item.slug).toBeGreaterThan(0);
        for (const triple of triples) {
          const filename = filenameFromCommand(triple.command);
          const before = triple.before
            .replaceAll("␠", " ")
            .replaceAll("⇥", "\t");
          const after = triple.after.replaceAll("␠", " ").replaceAll("⇥", "\t");
          const result = runExample({
            config: triple.config,
            input: before,
            filename,
            command: triple.command,
            crlfInput: triple.crlfInput
          });
          expect(result.status, item.slug + "\n" + result.stderr).toBe(0);
          stdoutMatchesAfter(result.stdout, after, triple.config);
        }
      }
    },
    { timeout: 20000 }
  );
});
