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
const DIRECTIVE_EXAMPLES_DIR = join(
  DOCS_DIR,
  "reference",
  "comment-directive-examples"
);
const DIRECTIVE_INDEX = join(
  DOCS_DIR,
  "reference",
  "comment-directive-examples.md"
);
const DIRECTIVE_REF = join(DOCS_DIR, "reference", "comment-directives.md");
const DIRECTIVE_GUIDE = join(DOCS_DIR, "guides", "comment-directives.md");
const BIN = resolve("target", "debug", "toml-fmt");

const DIRECTIVE_MATCHING_KEYS = new Set([
  "sort.method",
  "sort.table_keys_order",
  "expand.table_depth",
  "expand.inline_tables",
  "expand.tables",
  "collapse.table_depth",
  "collapse.arrays_of_tables",
  "collapse.empty_tables",
  "collapse.skip_on_max_line_length",
  "collapse.commented_only_tables",
  "collapse.tables",
  "quote.keys",
  "quote.style"
]);

const DIRECTIVE_ONLY_PAGES: { key: string; slug: string }[] = [
  { key: "sort.array_tables_order", slug: "sort-array-tables-order" },
  { key: "disable-file", slug: "disable-file" },
  { key: "disable", slug: "disable" }
];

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

const DIRECTIVE_MATCHING = CHECKLIST.filter((item) =>
  DIRECTIVE_MATCHING_KEYS.has(item.key)
);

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

type Section = { heading: string; body: string };

function splitSections(markdown: string): {
  preamble: string;
  sections: Section[];
} {
  const parts = markdown.split(/^## /m);
  const preamble = parts[0] ?? "";
  const sections = parts.slice(1).map((chunk) => {
    const newline = chunk.indexOf("\n");
    const heading = (newline === -1 ? chunk : chunk.slice(0, newline)).trim();
    const body = newline === -1 ? "" : chunk.slice(newline + 1);
    return { heading, body };
  });
  return { preamble, sections };
}

function defaultPageCommand(preamble: string): string | undefined {
  return parseFences(preamble)
    .findLast((fence) => fence.lang === "sh")
    ?.body.trim();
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

type VisualTriple = {
  heading: string;
  isDirective: boolean;
  config: string;
  before: string;
  after: string;
  command?: string;
  sectionCommand?: string;
  crlfInput: boolean;
};

function sectionTriples(markdown: string): VisualTriple[] {
  const { preamble, sections } = splitSections(markdown);
  const pageCommand = defaultPageCommand(preamble);
  const triples: VisualTriple[] = [];
  for (const section of sections) {
    const isDirective = section.heading.startsWith("Comment Directive");
    const fences = parseFences(section.body);
    const tomlFences = fences.filter((fence) => fence.lang === "toml");
    for (let i = 0; i + 2 < tomlFences.length; i += 3) {
      const config = tomlFences[i];
      const before = tomlFences[i + 1];
      const after = tomlFences[i + 2];
      const sectionCommand = fences
        .findLast((fence) => fence.lang === "sh" && fence.index < config.index)
        ?.body.trim();
      const prevEnd = i === 0 ? 0 : tomlFences[i - 1].index;
      const slice = section.body.slice(prevEnd, after.index);
      triples.push({
        heading: section.heading,
        isDirective,
        config: config.body,
        before: before.body,
        after: after.body,
        command: sectionCommand ?? pageCommand,
        sectionCommand,
        crlfInput: /Input line endings:\s*CRLF/.test(slice)
      });
    }
  }
  return triples;
}

function visualTriples(markdown: string): VisualTriple[] {
  return sectionTriples(markdown).filter((triple) => !triple.isDirective);
}

function directiveTriples(markdown: string): VisualTriple[] {
  return sectionTriples(markdown).filter((triple) => triple.isDirective);
}

function headingSlug(heading: string): string {
  return heading
    .toLowerCase()
    .replace(/[`*_~]/g, "")
    .replace(/[^a-z0-9\s-]/g, "")
    .trim()
    .replace(/\s+/g, "-");
}

function hasHeadingAnchor(markdown: string, anchor: string): boolean {
  const headings = [...markdown.matchAll(/^#{1,6}\s+(.+)$/gm)];
  return headings.some((match) => headingSlug(match[1]) === anchor);
}

function stdoutMatchesAfter(
  stdout: string,
  after: string,
  config: string,
  crlfInput: boolean
): void {
  const explicitLf = /end_of_line\s*=\s*"lf"/.test(config);
  const wantsCrlf =
    /end_of_line\s*=\s*"crlf"/.test(config) || (crlfInput && !explicitLf);
  const disablesFinalNewline = /insert_final_newline\s*=\s*false/.test(config);

  if (wantsCrlf) {
    expect(stdout.includes("\r\n")).toBe(true);
    expect(stdout.replace(/\r\n/g, "").includes("\n")).toBe(false);
    const normalized = stdout.replace(/\r\n/g, "\n");
    if (disablesFinalNewline) {
      expect(normalized.endsWith("\n")).toBe(false);
      expect(normalized + "\n").toBe(after);
      return;
    }
    expect(normalized).toBe(after);
    return;
  }

  expect(stdout.includes("\r\n")).toBe(false);
  if (disablesFinalNewline) {
    expect(stdout.endsWith("\n")).toBe(false);
    expect(stdout + "\n").toBe(after);
    return;
  }
  expect(stdout).toBe(after);
}

function verifyTriple(triple: VisualTriple, label: string): void {
  const filename = filenameFromCommand(triple.command);
  const before = triple.before.replaceAll("␠", " ").replaceAll("⇥", "\t");
  const after = triple.after.replaceAll("␠", " ").replaceAll("⇥", "\t");
  const result = runExample({
    config: triple.config,
    input: before,
    filename,
    command: triple.command,
    crlfInput: triple.crlfInput
  });
  expect(result.status, label + "\n" + result.stderr).toBe(0);
  stdoutMatchesAfter(result.stdout, after, triple.config, triple.crlfInput);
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
    const links = [
      ...index.matchAll(
        /\/toml-fmt\/reference\/configuration-examples\/([a-z0-9-]+)\//g
      )
    ];
    expect(links.length).toBeGreaterThan(0);
    for (const match of links) {
      expect(
        existsSync(join(EXAMPLES_DIR, match[1] + ".md")),
        "broken index link: " + match[0]
      ).toBe(true);
    }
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
            const stderrFence = fences.find((fence) =>
              fence.info.includes("stderr")
            );
            if (stderrFence) {
              expect(result.stderr, item.slug + " stderr").toBe(
                stderrFence.body
              );
            }
          }
          continue;
        }

        const triples = visualTriples(page);
        expect(triples.length, item.slug).toBeGreaterThan(0);
        for (const triple of triples) {
          verifyTriple(triple, item.slug);
        }
      }
    },
    { timeout: 20000 }
  );
});

describe("comment directive examples gallery", () => {
  test("directive index and directive-only pages exist with no stray files", () => {
    expect(existsSync(DIRECTIVE_INDEX), "missing directive index").toBe(true);
    for (const item of DIRECTIVE_ONLY_PAGES) {
      const path = join(DIRECTIVE_EXAMPLES_DIR, item.slug + ".md");
      expect(existsSync(path), "missing directive page for " + item.key).toBe(
        true
      );
    }
    const files = existsSync(DIRECTIVE_EXAMPLES_DIR)
      ? readdirSync(DIRECTIVE_EXAMPLES_DIR).filter((name) =>
          name.endsWith(".md")
        )
      : [];
    expect(files.toSorted()).toEqual(
      DIRECTIVE_ONLY_PAGES.map((item) => item.slug + ".md").toSorted()
    );
  });

  test("directive index links directive-only pages, matching config pages, placement, and inline-table syntax", () => {
    const index = readFileSync(DIRECTIVE_INDEX, "utf8");
    expect(index).toContain("/toml-fmt/reference/comment-directives/");
    expect(index).toContain("/toml-fmt/guides/comment-directives/");
    expect(index).toContain("= {");
    expect(index.toLowerCase()).toContain("document");
    expect(index.toLowerCase()).toContain("attached");
    for (const item of DIRECTIVE_ONLY_PAGES) {
      expect(index).toContain(
        "/toml-fmt/reference/comment-directive-examples/" + item.slug + "/"
      );
    }
    for (const item of DIRECTIVE_MATCHING) {
      expect(index).toContain(
        "/toml-fmt/reference/configuration-examples/" + item.slug + "/"
      );
    }
    const anchorLinks = [
      ...index.matchAll(/\/toml-fmt\/reference\/([^)#]+?)\/#([a-z0-9-]+)/g)
    ];
    expect(anchorLinks.length).toBeGreaterThan(0);
    for (const match of anchorLinks) {
      const target = join(DOCS_DIR, "reference", match[1] + ".md");
      expect(existsSync(target), "missing target for " + match[0]).toBe(true);
      expect(
        hasHeadingAnchor(readFileSync(target, "utf8"), match[2]),
        "missing anchor #" + match[2] + " in " + target
      ).toBe(true);
    }
  });

  test("reference and guide link the directive index and each supported key", () => {
    const ref = readFileSync(DIRECTIVE_REF, "utf8");
    expect(ref).toContain("/toml-fmt/reference/comment-directive-examples/");
    for (const item of DIRECTIVE_MATCHING) {
      expect(ref, item.key).toContain(
        "[`" +
          item.key +
          "`](/toml-fmt/reference/configuration-examples/" +
          item.slug +
          "/)"
      );
    }
    for (const item of DIRECTIVE_ONLY_PAGES) {
      expect(ref, item.key).toContain(
        "[`" +
          item.key +
          "`](/toml-fmt/reference/comment-directive-examples/" +
          item.slug +
          "/)"
      );
    }

    const guide = readFileSync(DIRECTIVE_GUIDE, "utf8");
    expect(guide).toContain("/toml-fmt/reference/comment-directive-examples/");
    expect(guide).not.toContain("## Before/After Examples");
  });

  test("matching configuration-example pages have Comment Directive sections and link back to reference", () => {
    expect(DIRECTIVE_MATCHING.length).toBe(DIRECTIVE_MATCHING_KEYS.size);
    for (const item of DIRECTIVE_MATCHING) {
      const page = readFileSync(join(EXAMPLES_DIR, item.slug + ".md"), "utf8");
      expect(page, item.slug + " ref link").toContain(
        "/toml-fmt/reference/comment-directives/"
      );
      const triples = directiveTriples(page);
      expect(triples.length, item.slug).toBeGreaterThanOrEqual(2);
      for (const triple of triples) {
        expect(triple.before, item.slug + ": " + triple.heading).toContain(
          "# toml-fmt:"
        );
        expect(triple.config, item.slug + ": " + triple.heading).toContain(
          "respect_editorconfig = false"
        );
      }
    }

    const expandDepth = readFileSync(
      join(EXAMPLES_DIR, "expand-table-depth.md"),
      "utf8"
    );
    const cliOverride = directiveTriples(expandDepth).find((triple) =>
      triple.sectionCommand?.includes("--expand-table-depth")
    );
    expect(cliOverride, "expand-table-depth CLI override example").toBeTruthy();

    const sortMethod = readFileSync(
      join(EXAMPLES_DIR, "sort-method.md"),
      "utf8"
    );
    expect(sortMethod).toContain("`method`");

    const tableKeysOrder = readFileSync(
      join(EXAMPLES_DIR, "sort-table-keys-order.md"),
      "utf8"
    );
    expect(directiveTriples(tableKeysOrder).length).toBeGreaterThanOrEqual(3);
    expect(tableKeysOrder).toContain("table_keys_order");
  });

  test("directive-only pages cover required scenarios and link back to reference", () => {
    for (const item of DIRECTIVE_ONLY_PAGES) {
      const page = readFileSync(
        join(DIRECTIVE_EXAMPLES_DIR, item.slug + ".md"),
        "utf8"
      );
      expect(visualTriples(page).length, item.slug + " untagged triples").toBe(
        0
      );
    }

    const aot = readFileSync(
      join(DIRECTIVE_EXAMPLES_DIR, "sort-array-tables-order.md"),
      "utf8"
    );
    expect(aot).toContain("/toml-fmt/reference/comment-directives/");
    expect(aot).toContain('"ascending"');
    expect(aot).toContain('"descending"');
    expect(aot).toContain("array_tables_order");
    expect(directiveTriples(aot).length).toBeGreaterThanOrEqual(3);

    const disableFile = readFileSync(
      join(DIRECTIVE_EXAMPLES_DIR, "disable-file.md"),
      "utf8"
    );
    expect(disableFile).toContain("/toml-fmt/reference/comment-directives/");
    expect(disableFile).toContain('disable-file = ["all"]');
    expect(disableFile).toContain("disable-file = []");
    expect(
      /end_of_line|insert_final_newline|trim_trailing_whitespace/.test(
        disableFile
      )
    ).toBe(true);
    const maskBeatsCli = directiveTriples(disableFile).find(
      (triple) =>
        triple.sectionCommand !== undefined &&
        / --[a-z-]+/.test(triple.sectionCommand.replace(/--config\s+\S+/, ""))
    );
    expect(
      maskBeatsCli,
      "disable-file CLI-cannot-re-enable example"
    ).toBeTruthy();

    const disableNode = readFileSync(
      join(DIRECTIVE_EXAMPLES_DIR, "disable.md"),
      "utf8"
    );
    expect(disableNode).toContain("/toml-fmt/reference/comment-directives/");
    expect(disableNode).toContain('disable = ["all"]');
    expect(disableNode).toContain("disable = []");
    expect(disableNode.toLowerCase()).toContain("barrier");
    expect(directiveTriples(disableNode).length).toBeGreaterThanOrEqual(4);
  });

  test(
    "all Comment Directive and Disable Mask examples match toml-fmt output",
    () => {
      ensureBinary();
      const pages = [
        ...DIRECTIVE_MATCHING.map((item) => ({
          label: item.slug,
          path: join(EXAMPLES_DIR, item.slug + ".md")
        })),
        ...DIRECTIVE_ONLY_PAGES.map((item) => ({
          label: item.slug,
          path: join(DIRECTIVE_EXAMPLES_DIR, item.slug + ".md")
        }))
      ];
      for (const entry of pages) {
        const page = readFileSync(entry.path, "utf8");
        const triples = directiveTriples(page);
        expect(triples.length, entry.label).toBeGreaterThan(0);
        for (const triple of triples) {
          expect(triple.before, entry.label + ": " + triple.heading).toContain(
            "# toml-fmt:"
          );
          expect(triple.config, entry.label + ": " + triple.heading).toContain(
            "respect_editorconfig = false"
          );
          verifyTriple(triple, entry.label + " (" + triple.heading + ")");
        }
      }
    },
    { timeout: 20000 }
  );
});
