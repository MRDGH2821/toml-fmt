---
description: Before/After examples for File Override collapse.tables path matching.
title: collapse.tables examples
---

In config files, `collapse.tables` is valid only inside `[override."<path-or-glob>"]`. Matching files collapse the listed paths into dotted keys.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml config.toml
```

## Matching `*.toml` collapses `server.tls`

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 2
[collapse]
table_depth = 2
[override."*.toml".collapse]
tables = ["server.tls"]
```

**Before**

```toml
[server.tls]
enabled = true

[server.tls.certs]
path = "a"
```

**After**

```toml
[server]
tls.enabled = true
tls.certs.path = "a"
```

## Without `collapse.tables`, the preserve band keeps headers

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 2
[collapse]
table_depth = 2
```

**Before**

```toml
[server.tls]
enabled = true

[server.tls.certs]
path = "a"
```

**After**

```toml
[server.tls]
enabled = true
certs.path = "a"
```

## Comment Directive: document scope

See the [Comment Directives Reference](/toml-fmt/reference/comment-directives/).

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 2
[collapse]
table_depth = 2
```

**Before**

```toml
# toml-fmt: collapse.tables = ["server.tls"]

[server.tls]
enabled = true

[server.tls.certs]
path = "a"
```

**After**

```toml
# toml-fmt: collapse.tables = ["server.tls"]

[server]
tls.enabled = true
tls.certs.path = "a"
```

## Comment Directive: node scope

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 2
[collapse]
table_depth = 2
```

**Before**

```toml
# toml-fmt: collapse.tables = ["server.tls"]
[server]
host = "localhost"

[server.http]
port = 80

[server.tls]
enabled = true
```

**After**

```toml
# toml-fmt: collapse.tables = ["server.tls"]
[server]
host = "localhost"
tls.enabled = true

[server.http]
port = 80
```
