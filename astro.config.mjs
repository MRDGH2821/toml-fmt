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
            }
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
              label: "Comment Directives",
              slug: "reference/comment-directives"
            },
            { label: "Troubleshooting", slug: "reference/troubleshooting" }
          ]
        }
      ]
    })
  ]
});
