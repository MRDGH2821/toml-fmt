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
          label: "Guides",
          items: [{ label: "Example Guide", slug: "guides/example" }]
        },
        {
          label: "Reference",
          items: [{ autogenerate: { directory: "reference" } }]
        }
      ]
    })
  ]
});
