# Changelog

All notable changes to this project will be documented in this file. See [conventional commits](https://www.conventionalcommits.org/) for commit guidelines.

---

## [0.3.0](https://github.com/MRDGH2821/toml-fmt/compare/v0.2.1..v0.3.0) - 2027-01-02

### Bug Fixes

- preserve outer decor when sorting inline tables - ([8c8cf59](https://github.com/MRDGH2821/toml-fmt/commit/8c8cf595c0b4a456c2076dc654102a848e5c8fab)) - MRDGH2821
- preserve outer decor when sorting arrays - ([933f91f](https://github.com/MRDGH2821/toml-fmt/commit/933f91f894a33feadb160d10204b2eafe88b2dcc)) - MRDGH2821
- allow multiline arrays inside inline tables in TOML v1.0.0 - ([fcd1cb0](https://github.com/MRDGH2821/toml-fmt/commit/fcd1cb05b33c9bc9be47e18d17209925e46c2f8c)) - MRDGH2821
- honor disable = ["sort.method"] at entry scope - ([f47c9a2](https://github.com/MRDGH2821/toml-fmt/commit/f47c9a24fd9d3292007b7c683b44085be8eb7806)) - MRDGH2821

### Documentation

- define Schema Order in the glossary - ([04c1bff](https://github.com/MRDGH2821/toml-fmt/commit/04c1bffc27baf2f70a4c1b49d6f495147d0a4a95)) - MRDGH2821
- document Schema Order and renamed order directives - ([e6489c2](https://github.com/MRDGH2821/toml-fmt/commit/e6489c26fd6b9441bc04d7da350eeb5d3fa1403f)) - MRDGH2821
- add Comment Directive before/after examples (#59) - ([17d335f](https://github.com/MRDGH2821/toml-fmt/commit/17d335f34c8f36b76a7b2aa52cad3e21d19f15a4)) - MRDGH2821
- add expand.tables and collapse.tables examples (#59) - ([e0b79e7](https://github.com/MRDGH2821/toml-fmt/commit/e0b79e785a4772be37d65596db575dd121976e3a)) - MRDGH2821
- fix CLI flags for collapse.skip_on_max_line_length example - ([7470fe6](https://github.com/MRDGH2821/toml-fmt/commit/7470fe6d3dfe1600320acc1c6c08d8f1828b5043)) - MRDGH2821
- add before/after examples for disable masks - ([2738ff4](https://github.com/MRDGH2821/toml-fmt/commit/2738ff4c8c9545ff080f25a55f5e943523a6dda6)) - MRDGH2821
- add Before/After examples for every config key - ([0595b42](https://github.com/MRDGH2821/toml-fmt/commit/0595b427bf0fdc7a7b79262b6151e7e9dbb6edbf)) - MRDGH2821
- match configuration example labels to the issue brief - ([d30d0f3](https://github.com/MRDGH2821/toml-fmt/commit/d30d0f35ec2ee04fcfc899336b52b3965124e260)) - MRDGH2821
- note Markdown limits on configuration example output - ([8f76b7c](https://github.com/MRDGH2821/toml-fmt/commit/8f76b7c0f4a6e321e2940ce505e48087dcce1f02)) - MRDGH2821
- add Comment Directive and Disable Mask example gallery - ([98ad9ee](https://github.com/MRDGH2821/toml-fmt/commit/98ad9ee5da7f812814383e89e3df88560bf5db8b)) - MRDGH2821
- link directive index entries to section anchors to fix jscpd clone - ([edf49ea](https://github.com/MRDGH2821/toml-fmt/commit/edf49eafb4640ec78732dec3efeb114a119b137e)) - MRDGH2821
- refine glossary and ADR disable-mask contracts - ([66fcee8](https://github.com/MRDGH2821/toml-fmt/commit/66fcee8717161b4463d129eab967fb3bde8b3925)) - MRDGH2821
- move 0.3.0 migration notes to a dedicated guide - ([7fb0a9f](https://github.com/MRDGH2821/toml-fmt/commit/7fb0a9fe2f26830a3ee05b60577cf56fce3eafc3)) - MRDGH2821
- fix accuracy conflicts across reference, guides, and galleries - ([e1bbcb5](https://github.com/MRDGH2821/toml-fmt/commit/e1bbcb5b3ad8fb302ae17f7b2eabf43924f7618f)) - MRDGH2821
- trim README to minimal quickstart and docs links - ([ba2d69a](https://github.com/MRDGH2821/toml-fmt/commit/ba2d69af92a10c384c1b7f8aea792d5a9a5f0640)) - MRDGH2821
- add minimal install guide to README - ([a9e983b](https://github.com/MRDGH2821/toml-fmt/commit/a9e983bb4740b3a9585a0e172d405c5f671b142b)) - MRDGH2821
- add mise install command to README - ([09871ba](https://github.com/MRDGH2821/toml-fmt/commit/09871ba7f12efa73534544ca55ba62db9d2da041)) - MRDGH2821

### Features

- nest sort options under [sort] - ([00965eb](https://github.com/MRDGH2821/toml-fmt/commit/00965ebbcec963aa9d27273cfab741ff02fa64f4)) - MRDGH2821
- add Schema Order for manifest table keys - ([3b30597](https://github.com/MRDGH2821/toml-fmt/commit/3b305975df4641c897500d7222698e7709e51d12)) - MRDGH2821
- rename order directives under sort - ([be49c43](https://github.com/MRDGH2821/toml-fmt/commit/be49c43186465a4e4d9b5dd95a082bf6a4bd00e2)) - MRDGH2821
- add CLI flags for sort order - ([4ae4dc7](https://github.com/MRDGH2821/toml-fmt/commit/4ae4dc7419a5ab0d981be50a50f5f8e6afb26c0f)) - MRDGH2821
- rewrite deprecated directive names with migrate - ([3594aa9](https://github.com/MRDGH2821/toml-fmt/commit/3594aa91e0a1acada177378bc87dce10e7803418)) - MRDGH2821

### Miscellaneous Chores

- **(copier)** update template - ([f930c8b](https://github.com/MRDGH2821/toml-fmt/commit/f930c8b9644adee75fbf20c4f2705ca6301ebf0c)) - MRDGH2821
- **(copier)** update template - ([ac10e80](https://github.com/MRDGH2821/toml-fmt/commit/ac10e804d183edc4b25a19c1085083ebcf8e444c)) - MRDGH2821
- **(github)** remove unused plan job from release workflow - ([e9f7a4e](https://github.com/MRDGH2821/toml-fmt/commit/e9f7a4e0876de67658ef735a2b8829011ab41b6a)) - MRDGH2821
- **(jscpd)** ignore configuration-examples in jscpd - ([e15dd5f](https://github.com/MRDGH2821/toml-fmt/commit/e15dd5fe271d0673514bf057881cc57621fd685a)) - MRDGH2821
- **(jscpd)** relax threshold to unblock MegaLinter - ([4df2c71](https://github.com/MRDGH2821/toml-fmt/commit/4df2c717709d26f0f2ee9dab4a71a1d48444726b)) - MRDGH2821
- **(jscpd)** ignore specific duplicate offenders for threshold=0 - ([fe0bbd2](https://github.com/MRDGH2821/toml-fmt/commit/fe0bbd20ba8a7299ea171515db5a770b4536af43)) - MRDGH2821
- **(jscpd)** ignore comment-directive-examples in jscpd - ([a1d4535](https://github.com/MRDGH2821/toml-fmt/commit/a1d4535aae90fe67f363ae00297c0c721b4a33c5)) - MRDGH2821
- log issue 53 implementation - ([ba037c9](https://github.com/MRDGH2821/toml-fmt/commit/ba037c9983d24453a1316feccee488b6832221c4)) - MRDGH2821
- log issue 53 verification - ([7fbee12](https://github.com/MRDGH2821/toml-fmt/commit/7fbee12dada3f372629c36f9c9aad0dfceb5ac96)) - MRDGH2821
- merge pull request #62 from MRDGH2821/MRDGH2821/fix/v1-multiline-arrays - ([c8bf8af](https://github.com/MRDGH2821/toml-fmt/commit/c8bf8afaa6f15dced337fd186028295c45cd6b12)) - Mihir Rabade
- merge main into preserve-sort-comments - ([f560a7b](https://github.com/MRDGH2821/toml-fmt/commit/f560a7bd1bbbb6261b5e4dbc890384a6da4c9562)) - MRDGH2821
- merge pull request #63 from MRDGH2821/MRDGH2821/fix/preserve-sort-comments - ([2c8d5ce](https://github.com/MRDGH2821/toml-fmt/commit/2c8d5ced885fbbd6f258ca7d013094cf7ebf24b5)) - Mihir Rabade
- merge main into nest-sort-config - ([137458e](https://github.com/MRDGH2821/toml-fmt/commit/137458e0a6dbf1ff636cf5e9fb9a0d3875ee25b7)) - MRDGH2821
- merge pull request #64 from MRDGH2821/MRDGH2821/feat/nest-sort-config - ([8f4adc1](https://github.com/MRDGH2821/toml-fmt/commit/8f4adc1cb40dd5eff25533dffd1dae650b6bdfe4)) - Mihir Rabade
- merge pull request #65 from MRDGH2821/MRDGH2821/docs/schema-order - ([596c228](https://github.com/MRDGH2821/toml-fmt/commit/596c2285a205a3c359169588673dc1463bebd0b4)) - Mihir Rabade
- update lockfile - ([16b7609](https://github.com/MRDGH2821/toml-fmt/commit/16b7609739f6d092431a395269102259f31db0bc)) - MRDGH2821
- merge pull request #66 from MRDGH2821/dev - ([186da1f](https://github.com/MRDGH2821/toml-fmt/commit/186da1fbb8e216b397be3a78aadf3926f24844a6)) - Mihir Rabade
- merge pull request #67 from MRDGH2821/MRDGH2821/refactor/atomic-schema-order-commits - ([ea635eb](https://github.com/MRDGH2821/toml-fmt/commit/ea635ebf19a89c910b8427c469607501f075c89f)) - Mihir Rabade
- merge pull request #69 from MRDGH2821/MRDGH2821/docs/comment-directives-before-after-59 - ([5aee9c8](https://github.com/MRDGH2821/toml-fmt/commit/5aee9c82d5b781cca87d498c0453e0a8ff96186e)) - Mihir Rabade
- merge pull request #70 from MRDGH2821/MRDGH2821/docs/comment-directives-before-after-59 - ([6114cf9](https://github.com/MRDGH2821/toml-fmt/commit/6114cf9f78d23b2645e3fbed7e133b7e0aa78b69)) - Mihir Rabade
- merge pull request #71 from MRDGH2821/MRDGH2821/fix/megalinter-jscpd-clone - ([8df2daf](https://github.com/MRDGH2821/toml-fmt/commit/8df2dafee5a4455794a99d9dd4cb95a6ccfa0d73)) - Mihir Rabade
- merge pull request #72 from MRDGH2821/MRDGH2821/fix/v0.3.0-accuracy - ([92eb9c3](https://github.com/MRDGH2821/toml-fmt/commit/92eb9c39ec62ac2dc91f5d8801e11d3e48d13614)) - Mihir Rabade

### Tests

- cover v1.0.0 multiline arrays in inline tables - ([d14a800](https://github.com/MRDGH2821/toml-fmt/commit/d14a800853e490cf6cec56806786b77944706ba8)) - MRDGH2821
- align Schema Order tests with the reviewed suite - ([c1bb9e1](https://github.com/MRDGH2821/toml-fmt/commit/c1bb9e166f8d5b1137bca03ff4692fb3cfe2be66)) - MRDGH2821
- increase gallery test timeout to avoid CI flake - ([bcb4293](https://github.com/MRDGH2821/toml-fmt/commit/bcb42932344e30a8b057e5d261647800d223d85e)) - MRDGH2821
- tighten config-examples gallery assertions - ([cff2c3b](https://github.com/MRDGH2821/toml-fmt/commit/cff2c3b8b5b958b5f9a3ddfed9da0fa77011e5da)) - MRDGH2821

### Build

- **(mise)** update lockfile - ([17fb52f](https://github.com/MRDGH2821/toml-fmt/commit/17fb52ffcc84c8803c249afa02a01edf852dd53b)) - MRDGH2821

---

## [0.2.1](https://github.com/MRDGH2821/toml-fmt/compare/v0.2.0..v0.2.1) - 2026-12-29

### Bug Fixes

- **(github)** pass TARGET to split shard builds - ([ce7df3c](https://github.com/MRDGH2821/toml-fmt/commit/ce7df3c0ccb890e176f65d48468757b347c369a7)) - MRDGH2821

### Miscellaneous Chores

- merge pull request #49 from MRDGH2821/chore/release-v0.2.0 - ([5ec2b62](https://github.com/MRDGH2821/toml-fmt/commit/5ec2b623e0c0043c99c53b83179d3ca4e54d2d40)) - Mihir Rabade

---

## [0.2.0](https://github.com/MRDGH2821/toml-fmt/compare/v0.1.2..v0.2.0) - 2026-12-29

### Bug Fixes

- **(megalinter)** remove duplicated code blocks - ([46a042d](https://github.com/MRDGH2821/toml-fmt/commit/46a042d0a8fbaa3282ef2555190d862474ce8b6f)) - MRDGH2821
- keep AOT sorting comments and directives stable - ([35a51f3](https://github.com/MRDGH2821/toml-fmt/commit/35a51f3ddc5b130e641234d9506bd31a886182b8)) - MRDGH2821
- honor CLI expand.tables descendants, anchor mixed disable-file lines, drop unused param - ([23fb60a](https://github.com/MRDGH2821/toml-fmt/commit/23fb60a380343ba291aedeed12bc27ec29e46152)) - MRDGH2821
- widen DisableMask to u64 with compile-time bound - ([d949bdc](https://github.com/MRDGH2821/toml-fmt/commit/d949bdcbdc2408519842e6a405e95cd3c41daf1c)) - MRDGH2821
- strip MD051 line-range fragments in research note - ([1ed6295](https://github.com/MRDGH2821/toml-fmt/commit/1ed6295f7067a83ea855750d86d98b8a825daf6e)) - MRDGH2821

### Documentation

- add config parsing and JSON Schema research notes - ([5d4f858](https://github.com/MRDGH2821/toml-fmt/commit/5d4f858030fc941c4a8b1f65fee2297325a6b94b)) - MRDGH2821
- add CLI completions and usage-rs research notes - ([caec230](https://github.com/MRDGH2821/toml-fmt/commit/caec230ef2e6a258d6e8649c3335635bef762467)) - MRDGH2821
- document schema directive and record ADR 0004 - ([ebd2336](https://github.com/MRDGH2821/toml-fmt/commit/ebd23366fd4236fba4db01ce529fc0346371f3a6)) - MRDGH2821
- add ADR 0005 for usage-rs CLI parser migration - ([6ef4731](https://github.com/MRDGH2821/toml-fmt/commit/6ef47319b9ff430e8202001d7cf8de45d96e4b4a)) - MRDGH2821
- record ADR 0003 for init and bare TTY - ([a72fc85](https://github.com/MRDGH2821/toml-fmt/commit/a72fc85c55f81e1e2efa8b1311dc8ef31aab15ce)) - MRDGH2821
- repair lychee-flagged research links - ([c277cdb](https://github.com/MRDGH2821/toml-fmt/commit/c277cdb5d8598a64aecda582250253cd1541fc78)) - MRDGH2821
- remove ephemeral spike reference from ADR 0005 - ([80e32e7](https://github.com/MRDGH2821/toml-fmt/commit/80e32e78fe35511b9f6df708642a3a45f9c7e952)) - MRDGH2821
- correct documentation accuracy gaps - ([648ca15](https://github.com/MRDGH2821/toml-fmt/commit/648ca1519356e1993d14858fc2849afed95654b6)) - MRDGH2821
- document disable masks and refresh project docs - ([31f33a9](https://github.com/MRDGH2821/toml-fmt/commit/31f33a99b2c4873bdc7d817a3dc93bcdd8754031)) - MRDGH2821
- clarify directive placement rules - ([69babd8](https://github.com/MRDGH2821/toml-fmt/commit/69babd85f333ac755fa0cfca48e6deaa1990a14b)) - MRDGH2821
- note disable mask for trim_trailing_whitespace - ([c1a94dd](https://github.com/MRDGH2821/toml-fmt/commit/c1a94dd6daa346442838c5403f7c1272549cebe0)) - MRDGH2821
- note sort_keys disable mask in fact ledger - ([4cd1c88](https://github.com/MRDGH2821/toml-fmt/commit/4cd1c88e2e047e3b1ed1b984fd0ead3342137ab9)) - MRDGH2821
- refresh ADR 0003 schema rationale - ([0bfb176](https://github.com/MRDGH2821/toml-fmt/commit/0bfb17610608cad9efdac054e96e287eccba5772)) - MRDGH2821
- record init subcommand in ADR 0005 - ([aaa6755](https://github.com/MRDGH2821/toml-fmt/commit/aaa67550b2831d0ad4d385943d7323557a5aa1e1)) - MRDGH2821
- correct remaining documentation accuracy gaps - ([0ebb3e1](https://github.com/MRDGH2821/toml-fmt/commit/0ebb3e174a74c9d643e0a472b7fe3e1d234a3447)) - MRDGH2821
- point release workflows to canonical rule - ([c98a9b9](https://github.com/MRDGH2821/toml-fmt/commit/c98a9b9eed8d848d32ce33a1bc1424487409bd0b)) - MRDGH2821
- record glossary, ADRs, and directive research for spec #38 - ([5acf5bc](https://github.com/MRDGH2821/toml-fmt/commit/5acf5bcd4a4bbfe00267e71a870642f28b7eec73)) - MRDGH2821
- align glossary, ADRs, and table-reshaping guide with spec #38 - ([d8efaf1](https://github.com/MRDGH2821/toml-fmt/commit/d8efaf1d54d67db977aae143e1be8d3969de6e36)) - MRDGH2821
- add superseded banner, record serde constraint, and note markdown rules - ([b521bc1](https://github.com/MRDGH2821/toml-fmt/commit/b521bc1821aa8eb0d341218ac41bff14ca3ba077)) - MRDGH2821
- update ADR 0005, contributing guide, and AI log - ([8eec994](https://github.com/MRDGH2821/toml-fmt/commit/8eec994e37a5b57e4da13d26db70ea6ff8c9676e)) - MRDGH2821
- drop hardcoded version line from getting-started tutorial - ([d37b174](https://github.com/MRDGH2821/toml-fmt/commit/d37b174f458ff0610280df57ff552e8a6c6421e0)) - MRDGH2821

### Features

- parse config via serde and generate Draft-07 JSON Schema - ([c7e0cc0](https://github.com/MRDGH2821/toml-fmt/commit/c7e0cc0274f6f2312b465016f4456ea44ef4148a)) - MRDGH2821
- migrate CLI parser to usage-rs with completion subcommand - ([bd79b69](https://github.com/MRDGH2821/toml-fmt/commit/bd79b69a2c1e5365934e3a2b722e9435917558dc)) - MRDGH2821
- merge issue #22 usage-rs migration into integration branch - ([06b8b32](https://github.com/MRDGH2821/toml-fmt/commit/06b8b32bbf316dcd6d935b8eefa0fd115adcb2d3)) - MRDGH2821
- merge issue #21 serde config and JSON Schema - ([ed564a3](https://github.com/MRDGH2821/toml-fmt/commit/ed564a3dd1e564d95d112d770e2783272eb7d182)) - MRDGH2821
- add init subcommand and bare-TTY usage hint - ([b8327a4](https://github.com/MRDGH2821/toml-fmt/commit/b8327a45d724cdb61b938437f84d3cff99750fb6)) - MRDGH2821
- merge issue #23 init subcommand and bare-TTY hint - ([bf12253](https://github.com/MRDGH2821/toml-fmt/commit/bf1225316ae2ad9416623499871464eba1149edf)) - MRDGH2821
- support per-option disable masks and disable-next-node - ([cfab7c9](https://github.com/MRDGH2821/toml-fmt/commit/cfab7c9cdbf20675011261d45fb26d90c8db105a)) - MRDGH2821
- add 1:1 editorconfig keys and respect_editorconfig - ([359ca1a](https://github.com/MRDGH2821/toml-fmt/commit/359ca1a0413c5e1de8d4dcda7b57bcccd5fc5abf)) - MRDGH2821
- add file overrides, expand/collapse tables, and drop sort files - ([7c39b5d](https://github.com/MRDGH2821/toml-fmt/commit/7c39b5d9afcaa6e75f39f71e2a2314fef730589e)) - MRDGH2821
- rename disable directives to disable-file and disable - ([c6eab39](https://github.com/MRDGH2821/toml-fmt/commit/c6eab39d34e0ceddc0a01e94fb779e50b4836eba)) - MRDGH2821
- expand opted-in inline tables into headers - ([f752aad](https://github.com/MRDGH2821/toml-fmt/commit/f752aad06a8af853b6f96fb11ebd24cfb86c8983)) - MRDGH2821
- add ignore_files glob lists to skip matching files - ([c04cd43](https://github.com/MRDGH2821/toml-fmt/commit/c04cd43a0fed4ff9e969629430f4a9cfcea563ce)) - MRDGH2821
- generate man page and CLI reference via usage CLI - ([946c170](https://github.com/MRDGH2821/toml-fmt/commit/946c1708947c3b5ca7554442c269c56b0f99e76c)) - MRDGH2821

### Miscellaneous Chores

- **(copier)** update template - ([6094892](https://github.com/MRDGH2821/toml-fmt/commit/60948925352ded42894ab3ba1b43b074bbf85222)) - MRDGH2821
- **(cspell)** add Rust and CLI research terms - ([d8b5271](https://github.com/MRDGH2821/toml-fmt/commit/d8b5271954bdfcb9d6185a43497e26311d809810)) - MRDGH2821
- **(cspell)** add rsplit - ([d5d0245](https://github.com/MRDGH2821/toml-fmt/commit/d5d0245ed423635d4e1fb7ec5221c9e62509428b)) - MRDGH2821
- **(cspell)** add MegaLinter-flagged project terms - ([e8c37bd](https://github.com/MRDGH2821/toml-fmt/commit/e8c37bd9894356f6249976bf3575725e25fee597)) - MRDGH2821
- **(cspell)** ignore agent transcript logs - ([f118e9f](https://github.com/MRDGH2821/toml-fmt/commit/f118e9ffaf4757b54b3a23312bfd0ba9c4bd6bdf)) - MRDGH2821
- **(hk)** use group exclude for markdown steps and preserve bun-fmt excludes - ([adacfe3](https://github.com/MRDGH2821/toml-fmt/commit/adacfe384350144f4ff3e0ef462cc2fcfe206ed3)) - MRDGH2821
- **(hk)** move cli-generated.md exclude for bun fmt to bunfig.toml - ([6b201f6](https://github.com/MRDGH2821/toml-fmt/commit/6b201f63d5eef0863f47128352bf8f0a54ca3853)) - MRDGH2821
- **(jscpd)** ignore generated docs/public/schema.json - ([d9433a2](https://github.com/MRDGH2821/toml-fmt/commit/d9433a224bcf36c75a5efc99cfc79db138762ea0)) - MRDGH2821
- update instructions - ([5883c65](https://github.com/MRDGH2821/toml-fmt/commit/5883c65c41b0aabee10cd2bfe9015e1ce15900af)) - MRDGH2821
- merge pull request #25 from MRDGH2821/mrdgh2821/chore/instructions-and-research - ([2947390](https://github.com/MRDGH2821/toml-fmt/commit/2947390f1f3fc658614bf49da04753809127aa80)) - Mihir Rabade
- merge origin/mrdgh2821/feat/schema-usage-rs-init into MRDGH2821/impl-21-schema - ([226752d](https://github.com/MRDGH2821/toml-fmt/commit/226752d06f4a31246fa3936d32b9f0fb988049b7)) - MRDGH2821
- merge pull request #30 from MRDGH2821/mrdgh2821/docs/adr-0005-spike-reference - ([e775163](https://github.com/MRDGH2821/toml-fmt/commit/e77516378a863ff074b50f0c5cb88f1213022c53)) - Mihir Rabade
- record AI work log for disable masks - ([c764bd5](https://github.com/MRDGH2821/toml-fmt/commit/c764bd50065943a304347239dd1ee51b871d4c64)) - MRDGH2821
- record AI work log for outdated docs fixes - ([bcf2a39](https://github.com/MRDGH2821/toml-fmt/commit/bcf2a392e093b18ba97bc739dead8173299a5dc7)) - MRDGH2821
- record AI work log for full docs accuracy audit - ([763d526](https://github.com/MRDGH2821/toml-fmt/commit/763d526de72ce079fbd86ca5ed63eab78cedbf72)) - MRDGH2821
- record AI work log for AOT sorting fixes - ([6b006a0](https://github.com/MRDGH2821/toml-fmt/commit/6b006a075fbbd0e68b89efccbab6d4764b55e6e9)) - MRDGH2821
- record AI work log for retrospective follow-ups - ([189e89e](https://github.com/MRDGH2821/toml-fmt/commit/189e89e449a4218e11c720cc9bfc05be2ad1b675)) - MRDGH2821
- record AI work log for MegaLinter fixes - ([43b736f](https://github.com/MRDGH2821/toml-fmt/commit/43b736f9d9ed33af9fc9eca785b050ba877004e0)) - MRDGH2821
- record AI work log for spec #38 review cleanup - ([054a91f](https://github.com/MRDGH2821/toml-fmt/commit/054a91f0af67dd87249d57be332abdf7cf33eeec)) - MRDGH2821
- merge pull request #47 from MRDGH2821/MRDGH2821/feat/usage-manpage-and-cli-docs - ([3479b3d](https://github.com/MRDGH2821/toml-fmt/commit/3479b3d38ce80ad3b97d7ccedf51919b03964f4c)) - Mihir Rabade
- merge pull request #48 from MRDGH2821/MRDGH2821/chore/pre-release-ci-and-docs-cleanup - ([9ab3821](https://github.com/MRDGH2821/toml-fmt/commit/9ab382130b30775342e5fd7a2ee0a3faa5cf6af7)) - Mihir Rabade

### Refactoring

- **(jscpd)** eliminate remaining Rust code clones - ([56ae3bc](https://github.com/MRDGH2821/toml-fmt/commit/56ae3bcd4458ce8f4fa210b832b863dc476238d3)) - MRDGH2821
- remove duplicate blocks in init tests and overrides - ([a7d83a0](https://github.com/MRDGH2821/toml-fmt/commit/a7d83a027a1de9fe3982110d2f48f66adfe85c4f)) - MRDGH2821
- merge init duplicate-code cleanup - ([a3bf5cb](https://github.com/MRDGH2821/toml-fmt/commit/a3bf5cbfb7daa29d47f1a39454a9ad8025723930)) - MRDGH2821

### Tests

- add formatter seam matrix and idempotency checks - ([db9313e](https://github.com/MRDGH2821/toml-fmt/commit/db9313e613487b735d918876b27be9dad401613a)) - MRDGH2821
- verify documented defaults flags and workflows - ([f134a85](https://github.com/MRDGH2821/toml-fmt/commit/f134a8595f1c6f665a9b0df4e7e98ecd99d1be1a)) - MRDGH2821
- cover empty override key and disallowed override files field - ([0c98581](https://github.com/MRDGH2821/toml-fmt/commit/0c9858147f84a09fd62e18227cf9aedb098779eb)) - MRDGH2821
- isolate remaining CLI integration tests from host config - ([c23ce68](https://github.com/MRDGH2821/toml-fmt/commit/c23ce68682b255b7d89e377ebe92eee8e55a913d)) - MRDGH2821

### Ci

- **(github)** run cargo tests when schema.json changes - ([b414c2c](https://github.com/MRDGH2821/toml-fmt/commit/b414c2c172a263d1ffe87b3331191bf8ce2dacf3)) - MRDGH2821
- **(github)** trigger cargo tests on usage spec changes - ([ce800fd](https://github.com/MRDGH2821/toml-fmt/commit/ce800fd9b10e28b895900347f7c1280f9201c00f)) - MRDGH2821

---

## [0.1.2](https://github.com/MRDGH2821/toml-fmt/compare/v0.1.1..v0.1.2) - 2026-12-27

### Bug Fixes

- build Windows MSVC targets with cargo-xwin - ([91ab9a1](https://github.com/MRDGH2821/toml-fmt/commit/91ab9a1f57e0157d0f4fbfba221fce477217de5a)) - MRDGH2821
- disable mise cache in release workflow - ([3050ad4](https://github.com/MRDGH2821/toml-fmt/commit/3050ad412b59f15467894304977efe08460d8133)) - MRDGH2821
- use partial by target to build - ([450e4b5](https://github.com/MRDGH2821/toml-fmt/commit/450e4b54537f16004c6896fa7b431caceccc5ab0)) - MRDGH2821

### Miscellaneous Chores

- **(copier)** update template - ([6e3a192](https://github.com/MRDGH2821/toml-fmt/commit/6e3a192e7b307cf7ef076cda5374b9834f971cc0)) - MRDGH2821
- **(cspell)** update words - ([5d8a80a](https://github.com/MRDGH2821/toml-fmt/commit/5d8a80a688897b1d44e76537629a5dfd652e694b)) - MRDGH2821
- **(mise)** add cross-compilation build tools - ([2838bba](https://github.com/MRDGH2821/toml-fmt/commit/2838bba0b962b9a5e1802295fe3c94f20b67d7b6)) - MRDGH2821
- record AI work log for v0.1.1 release fix - ([0e940f6](https://github.com/MRDGH2821/toml-fmt/commit/0e940f6a80ff990f62f8ec57c74e5baaf2850d26)) - MRDGH2821
- merge pull request #16 from MRDGH2821/MRDGH2821/chore/release-v0.1.1 - ([b36c457](https://github.com/MRDGH2821/toml-fmt/commit/b36c457476a28cfc9a6b9d3de649cd29a0fbbcd8)) - Mihir Rabade
- record AI work log for anodizer Windows build - ([ab033ca](https://github.com/MRDGH2821/toml-fmt/commit/ab033ca5cd6a165446aeba733b2d6be611f0a568)) - MRDGH2821
- record AI work log for MegaLinter zizmor fix - ([1253e24](https://github.com/MRDGH2821/toml-fmt/commit/1253e248138d455eeef467abd2e588ffdf4273f9)) - MRDGH2821
- record AI work log for atomic commits - ([7fffd2b](https://github.com/MRDGH2821/toml-fmt/commit/7fffd2b7b2353c94625f33b5c3154aa2ec4897d1)) - MRDGH2821
- install instructions - ([ea8923a](https://github.com/MRDGH2821/toml-fmt/commit/ea8923af307ccbfaea5b07941128692150ec021a)) - MRDGH2821
- update capa lockfile - ([bc1ce8e](https://github.com/MRDGH2821/toml-fmt/commit/bc1ce8eb1dd4ca4e03f0d420c94a3f6ae8e78749)) - MRDGH2821
- merge pull request #17 from MRDGH2821/MRDGH2821/fix/anodizer-windows-build - ([ff1416e](https://github.com/MRDGH2821/toml-fmt/commit/ff1416e9f4f69e76814722d917d114c36af001c3)) - Mihir Rabade

### Refactoring

- **(github)** build on push and release on tags - ([9e3de31](https://github.com/MRDGH2821/toml-fmt/commit/9e3de31a9ed35fe92812e07067f881122dbb7879)) - MRDGH2821

### Style

- format files - ([c0d250e](https://github.com/MRDGH2821/toml-fmt/commit/c0d250e42704e05b91591386cb944660f9017962)) - MRDGH2821

### Tests

- use toSorted in docs test - ([5aa78e6](https://github.com/MRDGH2821/toml-fmt/commit/5aa78e6868d039673f3b97083492949cd754ba29)) - MRDGH2821

### Build

- **(mise)** remove stale Zensical lockfiles - ([1bc7320](https://github.com/MRDGH2821/toml-fmt/commit/1bc7320d1e752d74aecdb1631242605d8ba7e9d4)) - MRDGH2821
- **(mise)** add rtk tool - ([ad4c7c0](https://github.com/MRDGH2821/toml-fmt/commit/ad4c7c0c3008586edfb255b13e52acf354a03380)) - MRDGH2821
- **(mise)** update lockfile - ([6dc7f6d](https://github.com/MRDGH2821/toml-fmt/commit/6dc7f6ddabafd2b703fe5b004e92fb8a12ec1eb2)) - MRDGH2821

---

## [0.1.1](https://github.com/MRDGH2821/toml-fmt/compare/v0.1.0..v0.1.1) - 2026-12-24

### Bug Fixes

- disable anodizer token preflight false-negative - ([43093d7](https://github.com/MRDGH2821/toml-fmt/commit/43093d70f25228a07b5ce3d658bffc9bd71541b1)) - MRDGH2821

### Miscellaneous Chores

- record AI work log for v0.1.0 release prep - ([2cdd86d](https://github.com/MRDGH2821/toml-fmt/commit/2cdd86d73292f8a8af503f9da8f234d505762ce1)) - MRDGH2821
- merge pull request #15 from MRDGH2821/MRDGH2821/chore/release-v0.1.0 - ([a0dd907](https://github.com/MRDGH2821/toml-fmt/commit/a0dd9070964550280ac3a3372135f90c80816447)) - Mihir Rabade

---

## [0.1.0] - 2026-12-24

### Bug Fixes

- default trim_trailing_whitespace to false - ([54e98f4](https://github.com/MRDGH2821/toml-fmt/commit/54e98f4cf1c291a24813febe6900d8f0edb41e8a)) - MRDGH2821
- use write_stderr_prefix for zero-width CLI errors - ([3e0a0e6](https://github.com/MRDGH2821/toml-fmt/commit/3e0a0e6754d5c9885c5dda04d60c6e8b25d0b71d)) - MRDGH2821
- resolve reshape, directive, sorting, and pass-order findings - ([b315eba](https://github.com/MRDGH2821/toml-fmt/commit/b315eba6b46368b8a2871c2bc348687d0a82f9e5)) - MRDGH2821
- resolve remaining PR 14 CI failures - ([986873c](https://github.com/MRDGH2821/toml-fmt/commit/986873c8a6d151135fcdef06f56ddc6b21cc0cc6)) - MRDGH2821
- anodizer config - ([f06e739](https://github.com/MRDGH2821/toml-fmt/commit/f06e739cc8b6987d34ba056a7e0ac457c222d63c)) - MRDGH2821

### Documentation

- add agent skills configuration docs - ([761935e](https://github.com/MRDGH2821/toml-fmt/commit/761935ee23eb51dc98c1b8ae89f42dccc10a6669)) - MRDGH2821
- add TOML formatter options research note - ([e1523ce](https://github.com/MRDGH2821/toml-fmt/commit/e1523ce582199b6b5846980ba4718991dbed80f8)) - MRDGH2821
- add domain glossary for toml-fmt - ([bb9022e](https://github.com/MRDGH2821/toml-fmt/commit/bb9022eb6710ba88ff375ab443ce814053983b9b)) - MRDGH2821
- add ADRs for toml_edit and stdout default - ([cb4dd44](https://github.com/MRDGH2821/toml-fmt/commit/cb4dd4419ba0248c50536ba130bb0fc430a23e70)) - MRDGH2821
- document toml-fmt CLI and configuration in README - ([82dcdd7](https://github.com/MRDGH2821/toml-fmt/commit/82dcdd7ecf2030d8a7113b714c3ed6a631d824bb)) - MRDGH2821
- add fact ledger and docs plan - ([09d057a](https://github.com/MRDGH2821/toml-fmt/commit/09d057a64f929deb33df81f9a53612b27c9efe4d)) - MRDGH2821
- add end-user Starlight documentation - ([9313a02](https://github.com/MRDGH2821/toml-fmt/commit/9313a02617922385836b7fd66315eed5d7cce46d)) - MRDGH2821
- add TOML comment directive style research - ([21e7147](https://github.com/MRDGH2821/toml-fmt/commit/21e714770fd21e195df914e8f0dfcebb7e0a9bb8)) - MRDGH2821
- document # toml-fmt: syntax and #: header anchoring - ([c4b728c](https://github.com/MRDGH2821/toml-fmt/commit/c4b728c5a49ae82aa53575d1ced5f51fcf333ae2)) - MRDGH2821
- fix relative and external links in research notes - ([cefe12b](https://github.com/MRDGH2821/toml-fmt/commit/cefe12b7ef8dcd59e51c40df1267e627e0fde3ff)) - MRDGH2821
- point prettier-plugin-toml citation at npm registry - ([4aebb98](https://github.com/MRDGH2821/toml-fmt/commit/4aebb982b02c588d1b6d569970cce2d56d574e72)) - MRDGH2821

### Features

- add technical writing pro max skills - ([4d738cb](https://github.com/MRDGH2821/toml-fmt/commit/4d738cbb59a28335bfe17e5f6b81b1c5ab02415f)) - MRDGH2821
- add minimal TOML v1.1.0 CLI and formatting seam - ([97a1c8d](https://github.com/MRDGH2821/toml-fmt/commit/97a1c8d2ea747915a36d3f5693c741182fb40094)) - MRDGH2821
- add layered config, editorconfig, and core formatting options - ([302c995](https://github.com/MRDGH2821/toml-fmt/commit/302c9951f953d7419ac69d59e9a53077506b56af)) - MRDGH2821
- add atomic in-place, --check, --diff, and directory traversal - ([2f2ecb3](https://github.com/MRDGH2821/toml-fmt/commit/2f2ecb342aa5a233545678910bb6850e1cb60f7b)) - MRDGH2821
- add general sorting options and version_sort comparison method - ([4815cdd](https://github.com/MRDGH2821/toml-fmt/commit/4815cdde439713deadad67eaad6f1da08cb9e0ef)) - MRDGH2821
- add key unquoting and quote-style normalization - ([48fbcdc](https://github.com/MRDGH2821/toml-fmt/commit/48fbcdc41b96fe35e4a6d5a92d156f89dd53cff5)) - MRDGH2821
- add targeted Array-of-Tables Sort Rules - ([1690778](https://github.com/MRDGH2821/toml-fmt/commit/16907784ebc3bd80a8222633f7c071c3d5f1dd65)) - MRDGH2821
- add depth-limited table collapse and expansion - ([f7750ff](https://github.com/MRDGH2821/toml-fmt/commit/f7750fff760974e96d6205428ca9d1b4737a49b8)) - MRDGH2821
- add document and value Comment Directives - ([954a3da](https://github.com/MRDGH2821/toml-fmt/commit/954a3da85e45e4adf37f5c1e2f6eea31b4991d28)) - MRDGH2821
- replace Zensical with root Starlight docs site - ([e4b0f88](https://github.com/MRDGH2821/toml-fmt/commit/e4b0f883a8ec1430d2197bf1d2bf2027cf47ceb1)) - MRDGH2821
- consolidate directives onto # toml-fmt: and anchor leading #: headers - ([2b501f8](https://github.com/MRDGH2821/toml-fmt/commit/2b501f8273edde7bac1b70208adbea52fce51063)) - MRDGH2821

### Miscellaneous Chores

- **(copier)** initialise repo - ([5ca70aa](https://github.com/MRDGH2821/toml-fmt/commit/5ca70aa2cd11f40d85efbda132a66b1dc997c4eb)) - MRDGH2821
- **(cspell)** allow Pocock spelling - ([454a3d8](https://github.com/MRDGH2821/toml-fmt/commit/454a3d816866e8cead9e341303936ea7ee07167e)) - MRDGH2821
- **(cspell)** allow TOML formatter research terms - ([e8e38c7](https://github.com/MRDGH2821/toml-fmt/commit/e8e38c7416d2a41f47eac95d0e350f9a8bafb679)) - MRDGH2821
- **(cspell)** allow glossary and ADR terms - ([0f7bfbe](https://github.com/MRDGH2821/toml-fmt/commit/0f7bfbe6f22d1bebcc1cec416a56366082a8d5b4)) - MRDGH2821
- **(cspell)** allow libc crate name - ([2f98efe](https://github.com/MRDGH2821/toml-fmt/commit/2f98efebd275d4692cdff9e9f584c077047197e5)) - MRDGH2821
- **(cspell)** allow Diátaxis and withastro spelling - ([f70cf3f](https://github.com/MRDGH2821/toml-fmt/commit/f70cf3f1ad235bd9bf26ae2c932d7b530846e0c8)) - MRDGH2821
- **(cspell)** allow rustc spelling - ([a43204f](https://github.com/MRDGH2821/toml-fmt/commit/a43204f18b14750607377038872630d656bc39c3)) - MRDGH2821
- **(cspell)** allow rignore filename token - ([aa37a36](https://github.com/MRDGH2821/toml-fmt/commit/aa37a362c9dae968c800d4552084272a36a1df35)) - MRDGH2821
- **(cspell)** allow directive research terms - ([d4c95b2](https://github.com/MRDGH2821/toml-fmt/commit/d4c95b2a9f1a5bd6c8d61c42b09a3c870fe0493b)) - MRDGH2821
- **(cspell)** allow changelog contributor names - ([f5cad88](https://github.com/MRDGH2821/toml-fmt/commit/f5cad88c2feaff4a5132158bbf48d5dbde1e985d)) - MRDGH2821
- **(github)** deploy Starlight docs with withastro/action - ([157d738](https://github.com/MRDGH2821/toml-fmt/commit/157d738ab69d3051c6f3856b3b8cf1092f0f38bd)) - MRDGH2821
- **(megalinter)** exclude Starlight base-path links from lychee - ([e9e8f55](https://github.com/MRDGH2821/toml-fmt/commit/e9e8f552316888b0f68afafdd697b617cb0fb53b)) - MRDGH2821
- **(megalinter)** exclude resolved /toml-fmt/ paths in lychee - ([49fb7fa](https://github.com/MRDGH2821/toml-fmt/commit/49fb7fa47ccb03920eeb7354de617da886315f7e)) - MRDGH2821
- **(mise)** remove Zensical docs tool config - ([7648aae](https://github.com/MRDGH2821/toml-fmt/commit/7648aae8558ca446dbdf824bb72ca56451e75c9c)) - MRDGH2821
- **(mise)** add node_modules/.bin to PATH - ([c04a452](https://github.com/MRDGH2821/toml-fmt/commit/c04a452c5157e6346151b0dd27dece34f32e0408)) - MRDGH2821
- register agent skills instructions in capa config - ([f131476](https://github.com/MRDGH2821/toml-fmt/commit/f131476677bbc3328153781a7e60bf3c47175712)) - MRDGH2821
- record AI work log for agent skills setup - ([5be06c6](https://github.com/MRDGH2821/toml-fmt/commit/5be06c616fba92d7d943f19d6d7637ff6a37cdcb)) - MRDGH2821
- record AI work log for technical writing skills - ([30389ca](https://github.com/MRDGH2821/toml-fmt/commit/30389ca41af6dfa679c6acef6a2bf5c19ec8b101)) - MRDGH2821
- record AI work log for formatter options research - ([f073ef6](https://github.com/MRDGH2821/toml-fmt/commit/f073ef611bfa00792d82cf9375d53f48a94aeb10)) - MRDGH2821
- record AI work log for design interview - ([49fdc30](https://github.com/MRDGH2821/toml-fmt/commit/49fdc3023c0b949e2a99cfcf1462ea00619aecde)) - MRDGH2821
- ignore license file formatting - ([a1001b7](https://github.com/MRDGH2821/toml-fmt/commit/a1001b7f2556eb842d2d94b288b9cbdcfa45ee60)) - MRDGH2821
- merge pull request #2 from MRDGH2821/MRDGH2821/feat/add-technical-writing-skills - ([814c68c](https://github.com/MRDGH2821/toml-fmt/commit/814c68c93ec86bedb883ba61f17308717b6db771)) - Mihir Rabade
- record AI work log for ticket #3 - ([887379e](https://github.com/MRDGH2821/toml-fmt/commit/887379ee75eb9078e4b093f896a8fa995d55c462)) - MRDGH2821
- record AI work log for ticket #5 - ([8799150](https://github.com/MRDGH2821/toml-fmt/commit/8799150b49b77871fb1e0fe8c269c8577055fbe9)) - MRDGH2821
- record AI work log for ticket #4 - ([a5ca2bf](https://github.com/MRDGH2821/toml-fmt/commit/a5ca2bff187e81e7d81a382442cac5696d907718)) - MRDGH2821
- merge MRDGH2821/feat/toml-fmt-cli into config-core-fmt - ([a4ad033](https://github.com/MRDGH2821/toml-fmt/commit/a4ad033db0448f2961b0a5d09b375fa8028a99c6)) - MRDGH2821
- record AI work log for ticket #7 - ([994bb4c](https://github.com/MRDGH2821/toml-fmt/commit/994bb4c3ba4ad7a3664b9762699ad0fa5451ad1f)) - MRDGH2821
- record AI work log for ticket #8 - ([3ec1bb9](https://github.com/MRDGH2821/toml-fmt/commit/3ec1bb9af702b0f3717b40f1f08a023540762785)) - MRDGH2821
- merge ticket #8 quoting into integration branch - ([bb53f5e](https://github.com/MRDGH2821/toml-fmt/commit/bb53f5e4469de92b6f4afb351b46ce17522327cc)) - MRDGH2821
- record AI work log for ticket #9 - ([bc12e90](https://github.com/MRDGH2821/toml-fmt/commit/bc12e906458228a90909e367ae3e16784e58dbeb)) - MRDGH2821
- record AI work log for ticket #6 - ([0db00f2](https://github.com/MRDGH2821/toml-fmt/commit/0db00f2f21ee095370b8ef973e9f3ed3b6e2588e)) - MRDGH2821
- merge MRDGH2821/feat/toml-fmt-cli into table-reshape - ([2cb79b2](https://github.com/MRDGH2821/toml-fmt/commit/2cb79b27aa691605cb3defbc4063594eb62a29e4)) - MRDGH2821
- merge ticket #6 table reshape into integration branch - ([4e2ec0d](https://github.com/MRDGH2821/toml-fmt/commit/4e2ec0dc9267f734565637b1a50fa48033745aac)) - MRDGH2821
- merge MRDGH2821/feat/toml-fmt-cli into array-table-sort - ([255d1a5](https://github.com/MRDGH2821/toml-fmt/commit/255d1a59b2899cdec6fd46ab217c20e5e8409fe9)) - MRDGH2821
- record AI work log for ticket #10 - ([cba7e9c](https://github.com/MRDGH2821/toml-fmt/commit/cba7e9ca87b2304b9f741416047e45d6dbe18d5c)) - MRDGH2821
- record AI work log for review findings fixes - ([fe44f15](https://github.com/MRDGH2821/toml-fmt/commit/fe44f15c31432d3ce4498e490c52344a8974e9a5)) - MRDGH2821
- delete technical writing pro max skills - ([555e0b0](https://github.com/MRDGH2821/toml-fmt/commit/555e0b02fd67cfa8c729a86e5df6c0c50637dee3)) - MRDGH2821
- record AI work log for Starlight docs migration - ([0aae35c](https://github.com/MRDGH2821/toml-fmt/commit/0aae35c450d35f4803afef867cf2c01612974a70)) - MRDGH2821
- merge branch 'MRDGH2821/feat/toml-fmt-cli' into MRDGH2821/feat/starlight-docs - ([157a0ac](https://github.com/MRDGH2821/toml-fmt/commit/157a0acda3907043d68d56e79c888b4fec50778b)) - MRDGH2821
- add needed technical-writing-pro-max skills - ([d4058f4](https://github.com/MRDGH2821/toml-fmt/commit/d4058f4643dc378e2d01676af26139c671bfc5a0)) - MRDGH2821
- record AI work log for docs skills - ([2e7b5da](https://github.com/MRDGH2821/toml-fmt/commit/2e7b5dada14535f7fb56d3125fb9ca7a12f5e960)) - MRDGH2821
- record AI work log for end-user docs - ([a42cc1c](https://github.com/MRDGH2821/toml-fmt/commit/a42cc1c42474f615176d643548e500670d5ff51d)) - MRDGH2821
- override css-select, css-what, and domutils to patched versions - ([c01cf99](https://github.com/MRDGH2821/toml-fmt/commit/c01cf99aaaf51ef271b25d3116d6dac715940bff)) - MRDGH2821
- record AI work log for CI fixes - ([592dc2b](https://github.com/MRDGH2821/toml-fmt/commit/592dc2b7d143accf029f232f2d05fb68946d281f)) - MRDGH2821
- record AI work log for directive consolidation and CI fixes - ([0d6fec9](https://github.com/MRDGH2821/toml-fmt/commit/0d6fec90d18586d22d992338786e17763f9fe0cc)) - MRDGH2821
- record AI work log for formatter research link fix - ([e7c1bf9](https://github.com/MRDGH2821/toml-fmt/commit/e7c1bf91988cd7d51b9c345ea4c6e89dd35d7bf7)) - MRDGH2821
- merge pull request #14 from MRDGH2821/MRDGH2821/fix/ci-failures - ([81cd2bb](https://github.com/MRDGH2821/toml-fmt/commit/81cd2bb06628e98371d389ea91863a866c2795df)) - Mihir Rabade

### Refactoring

- extract shared integration test helpers into tests/common - ([120294f](https://github.com/MRDGH2821/toml-fmt/commit/120294f08ccb608b413e0721c8e189b2085768f6)) - MRDGH2821
- extract shared helpers to eliminate source duplicates - ([120c31e](https://github.com/MRDGH2821/toml-fmt/commit/120c31e27139b3efe6b2b8f62a995e764799fdd9)) - MRDGH2821
- share CLI assertions in tests/common - ([94e4dcd](https://github.com/MRDGH2821/toml-fmt/commit/94e4dcd5ce6eaff7fc80da3c222cb428442241ce)) - MRDGH2821

### Tests

- use current_dir root for base_dir assertion on Windows - ([ebed64e](https://github.com/MRDGH2821/toml-fmt/commit/ebed64ece33d98d395093a33f59e16ebe5b93653)) - MRDGH2821
- add Starlight docs smoke test for bun-test - ([83abe40](https://github.com/MRDGH2821/toml-fmt/commit/83abe4061bf1cfbe48f0053d0c0b67633f4998a7)) - MRDGH2821

<!-- generated by git-cliff -->
