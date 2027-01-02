// @ts-check
import starlight from "@astrojs/starlight";
import { defineConfig } from "astro/config";

// https://astro.build/config
export default defineConfig({
  srcDir: "./docs",
  publicDir: "./docs/public",
  outDir: "./dist",
  site: "https://mrdgh2821.github.io",
  base: "/toml-fmt",
  integrations: [
    starlight({
      title: "toml-fmt",
      social: [
        {
          icon: "github",
          label: "GitHub",
          href: "https://github.com/MRDGH2821/toml-fmt"
        }
      ],
      sidebar: [
        {
          label: "Tutorials",
          items: [
            { label: "Getting Started", slug: "tutorials/getting-started" }
          ]
        },
        {
          label: "Guides",
          items: [
            { label: "Configuration", slug: "guides/configuration" },
            { label: "Table Reshaping", slug: "guides/table-reshaping" },
            {
              label: "Sorting and Quoting",
              slug: "guides/sorting-and-quoting"
            },
            { label: "Comment Directives", slug: "guides/comment-directives" },
            {
              label: "CI and .editorconfig",
              slug: "guides/ci-and-editorconfig"
            },
            { label: "Migrate to 0.3.0", slug: "guides/migrating-to-0-3" }
          ]
        },
        {
          label: "Explanation",
          items: [{ label: "Core Concepts", slug: "explanation/concepts" }]
        },
        {
          label: "Reference",
          items: [
            { label: "CLI", slug: "reference/cli" },
            {
              label: "CLI Reference (Auto-generated)",
              slug: "reference/cli-generated"
            },
            { label: "Configuration", slug: "reference/configuration" },
            {
              label: "Configuration examples",
              collapsed: true,
              items: [
                {
                  label: "Index",
                  slug: "reference/configuration-examples"
                },
                {
                  label: "Core",
                  collapsed: true,
                  items: [
                    {
                      label: "toml_version",
                      slug: "reference/configuration-examples/toml-version"
                    },
                    {
                      label: "indent_style",
                      slug: "reference/configuration-examples/indent-style"
                    },
                    {
                      label: "indent_size",
                      slug: "reference/configuration-examples/indent-size"
                    },
                    {
                      label: "tab_width",
                      slug: "reference/configuration-examples/tab-width"
                    },
                    {
                      label: "max_line_length",
                      slug: "reference/configuration-examples/max-line-length"
                    },
                    {
                      label: "respect_editorconfig",
                      slug: "reference/configuration-examples/respect-editorconfig"
                    },
                    {
                      label: "end_of_line",
                      slug: "reference/configuration-examples/end-of-line"
                    },
                    {
                      label: "insert_final_newline",
                      slug: "reference/configuration-examples/insert-final-newline"
                    },
                    {
                      label: "trim_trailing_whitespace",
                      slug: "reference/configuration-examples/trim-trailing-whitespace"
                    },
                    {
                      label: "array_trailing_comma",
                      slug: "reference/configuration-examples/array-trailing-comma"
                    },
                    {
                      label: "table_blank_lines",
                      slug: "reference/configuration-examples/table-blank-lines"
                    },
                    {
                      label: "allowed_blank_lines",
                      slug: "reference/configuration-examples/allowed-blank-lines"
                    },
                    {
                      label: "align_entries",
                      slug: "reference/configuration-examples/align-entries"
                    },
                    {
                      label: "align_comments",
                      slug: "reference/configuration-examples/align-comments"
                    },
                    {
                      label: "ignore_files",
                      slug: "reference/configuration-examples/ignore-files"
                    }
                  ]
                },
                {
                  label: "Table reshaping",
                  collapsed: true,
                  items: [
                    {
                      label: "expand.table_depth",
                      slug: "reference/configuration-examples/expand-table-depth"
                    },
                    {
                      label: "expand.inline_tables",
                      slug: "reference/configuration-examples/expand-inline-tables"
                    },
                    {
                      label: "expand.empty_inline_tables",
                      slug: "reference/configuration-examples/expand-empty-inline-tables"
                    },
                    {
                      label: "expand.nested_inline_tables",
                      slug: "reference/configuration-examples/expand-nested-inline-tables"
                    },
                    {
                      label: "expand.explicit_inline_tables",
                      slug: "reference/configuration-examples/expand-explicit-inline-tables"
                    },
                    {
                      label: "collapse.table_depth",
                      slug: "reference/configuration-examples/collapse-table-depth"
                    },
                    {
                      label: "collapse.arrays_of_tables",
                      slug: "reference/configuration-examples/collapse-arrays-of-tables"
                    },
                    {
                      label: "collapse.empty_tables",
                      slug: "reference/configuration-examples/collapse-empty-tables"
                    },
                    {
                      label: "collapse.skip_on_max_line_length",
                      slug: "reference/configuration-examples/collapse-skip-on-max-line-length"
                    },
                    {
                      label: "collapse.commented_only_tables",
                      slug: "reference/configuration-examples/collapse-commented-only-tables"
                    },
                    {
                      label: "expand.tables",
                      slug: "reference/configuration-examples/expand-tables"
                    },
                    {
                      label: "collapse.tables",
                      slug: "reference/configuration-examples/collapse-tables"
                    }
                  ]
                },
                {
                  label: "Sorting",
                  collapsed: true,
                  items: [
                    {
                      label: "sort.keys",
                      slug: "reference/configuration-examples/sort-keys"
                    },
                    {
                      label: "sort.tables",
                      slug: "reference/configuration-examples/sort-tables"
                    },
                    {
                      label: "sort.arrays",
                      slug: "reference/configuration-examples/sort-arrays"
                    },
                    {
                      label: "sort.inline_tables",
                      slug: "reference/configuration-examples/sort-inline-tables"
                    },
                    {
                      label: "sort.method",
                      slug: "reference/configuration-examples/sort-method"
                    },
                    {
                      label: "sort.table_keys_order",
                      slug: "reference/configuration-examples/sort-table-keys-order"
                    }
                  ]
                },
                {
                  label: "Array-of-Tables Sort Rule",
                  collapsed: true,
                  items: [
                    {
                      label: "path",
                      slug: "reference/configuration-examples/sort-array-of-tables-path"
                    },
                    {
                      label: "by",
                      slug: "reference/configuration-examples/sort-array-of-tables-by"
                    },
                    {
                      label: "order",
                      slug: "reference/configuration-examples/sort-array-of-tables-order"
                    },
                    {
                      label: "method",
                      slug: "reference/configuration-examples/sort-array-of-tables-method"
                    }
                  ]
                },
                {
                  label: "Quoting",
                  collapsed: true,
                  items: [
                    {
                      label: "quote.keys",
                      slug: "reference/configuration-examples/quote-keys"
                    },
                    {
                      label: "quote.style",
                      slug: "reference/configuration-examples/quote-style"
                    }
                  ]
                }
              ]
            },
            {
              label: "Comment Directives",
              slug: "reference/comment-directives"
            },
            {
              label: "Comment Directive examples",
              collapsed: true,
              items: [
                {
                  label: "Index",
                  slug: "reference/comment-directive-examples"
                },
                {
                  label: "sort.array_tables_order",
                  slug: "reference/comment-directive-examples/sort-array-tables-order"
                },
                {
                  label: "disable-file",
                  slug: "reference/comment-directive-examples/disable-file"
                },
                {
                  label: "disable",
                  slug: "reference/comment-directive-examples/disable"
                }
              ]
            },
            { label: "Troubleshooting", slug: "reference/troubleshooting" }
          ]
        }
      ]
    })
  ]
});
