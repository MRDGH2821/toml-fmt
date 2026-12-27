# Changelog

All notable changes to this project will be documented in this file. See [conventional commits](https://www.conventionalcommits.org/) for commit guidelines.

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
