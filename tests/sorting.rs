mod common;

use common::fmt_with;
use toml_fmt::{Config, SortMethod};

#[test]
fn sorting_config_defaults_match_spec() {
    let cfg = Config::default();
    assert!(!cfg.sort_keys);
    assert!(!cfg.sort_tables);
    assert!(!cfg.sort_arrays);
    assert!(!cfg.sort_inline_tables);
    assert_eq!(cfg.sort_method, SortMethod::Lexicographic);
}

#[test]
fn sort_keys_sorts_root_nested_and_dotted_tables_preserving_comments() {
    let cfg = Config {
        sort_keys: true,
        ..Config::default()
    };
    let input = "\
# root z
z = 1 # inline z
# root a
a = 2 # inline a

[sec]
# sec c
c = 3
b.y = 4
b.x = 5
a = 6
";
    let expected = "\
# root a
a = 2 # inline a
# root z
z = 1 # inline z

[sec]
a = 6
b.x = 5
b.y = 4
# sec c
c = 3
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn sort_inline_tables_preserves_outer_comments_and_keeps_array_multiline() {
    let cfg = Config {
        sort_inline_tables: true,
        ..Config::default()
    };

    // Comment before a 2-key inline table inside an array (already sorted and unsorted).
    for input in [
        "a = [\n  # comment\n  { a = \"1\", b = \"2\" }\n]\n",
        "a = [\n  # comment\n  { b = \"2\", a = \"1\" }\n]\n",
    ] {
        let expected = "a = [\n  # comment\n  { a = \"1\", b = \"2\" },\n]\n";
        let out = fmt_with(input, &cfg);
        assert_eq!(out, expected);
        assert_eq!(fmt_with(&out, &cfg), expected);
    }

    // Trailing comment after a top-level inline table.
    let top = "a = { b = 2, a = 1 } # after\n";
    let top_expected = "a = { a = 1, b = 2 } # after\n";
    let top_out = fmt_with(top, &cfg);
    assert_eq!(top_out, top_expected);
    assert_eq!(fmt_with(&top_out, &cfg), top_expected);

    // Outer and inner comments together on an inline table inside an array.
    let inner = "\
a = [
  # outer note
  {
    # about b
    b = 2, # inline b
    # about a
    a = 1, # inline a
  }, # outer after
]
";
    let inner_expected = "\
a = [
  # outer note
  {
    # about a
    a = 1, # inline a
    # about b
    b = 2, # inline b
  }, # outer after
]
";
    let inner_out = fmt_with(inner, &cfg);
    assert_eq!(inner_out, inner_expected);
    assert_eq!(fmt_with(&inner_out, &cfg), inner_expected);
}

#[test]
fn sort_keys_version_sort_orders_numeric_leading_zeros_operators_and_case() {
    let vs_cfg = Config {
        sort_keys: true,
        sort_method: SortMethod::VersionSort,
        ..Config::default()
    };
    let lex_cfg = Config {
        sort_keys: true,
        sort_method: SortMethod::Lexicographic,
        ..Config::default()
    };

    // u8..u256
    let u_input = "\
u256 = 1
u8 = 2
u64 = 3
u16 = 4
u128 = 5
u32 = 6
";
    assert_eq!(
        fmt_with(u_input, &vs_cfg),
        "u8 = 2\nu16 = 4\nu32 = 6\nu64 = 3\nu128 = 5\nu256 = 1\n"
    );
    assert_eq!(
        fmt_with(u_input, &lex_cfg),
        "u128 = 5\nu16 = 4\nu256 = 1\nu32 = 6\nu64 = 3\nu8 = 2\n"
    );

    // v000..v10 with leading-zero tie-breaker
    let v_input = "\
v10 = 1
v1 = 2
v01 = 3
v0 = 4
v00 = 5
v000 = 6
v9 = 7
";
    assert_eq!(
        fmt_with(v_input, &vs_cfg),
        "v000 = 6\nv00 = 5\nv0 = 4\nv01 = 3\nv1 = 2\nv9 = 7\nv10 = 1\n"
    );
    assert_eq!(
        fmt_with(v_input, &lex_cfg),
        "v0 = 4\nv00 = 5\nv000 = 6\nv01 = 3\nv1 = 2\nv10 = 1\nv9 = 7\n"
    );

    // Leading-zero tie-breaker runs AFTER all chunks are compared
    let late_tie = "\
v1b = 1
v01b = 2
v1a = 3
v01a = 4
";
    assert_eq!(
        fmt_with(late_tie, &vs_cfg),
        "v01a = 4\nv1a = 3\nv01b = 2\nv1b = 1\n"
    );

    // Version operators, separators (_ == -), and shorter prefix
    let op_input = "\
\"pydantic-core\" = 1
\"pydantic>=0.1.0\" = 2
\"pydantic==0.1.0\" = 3
pydantic = 4
\"pydantic===0.1.0\" = 5
\"pydantic!=0.1.0\" = 6
\"pydantic~=0.1.0\" = 7
\"pydantic~>0.1.0\" = 8
\"pydantic>0.1.0\" = 9
\"pydantic<0.1.0\" = 10
\"pydantic<=0.1.0\" = 11
\"pydantic=0.1.0\" = 12
\"pydantic^0.1.0\" = 13
\"pydantic~0.1.0\" = 14
";
    assert_eq!(
        fmt_with(op_input, &vs_cfg),
        "\
pydantic = 4
\"pydantic!=0.1.0\" = 6
\"pydantic<0.1.0\" = 10
\"pydantic<=0.1.0\" = 11
\"pydantic=0.1.0\" = 12
\"pydantic==0.1.0\" = 3
\"pydantic===0.1.0\" = 5
\"pydantic>0.1.0\" = 9
\"pydantic>=0.1.0\" = 2
\"pydantic^0.1.0\" = 13
\"pydantic~0.1.0\" = 14
\"pydantic~=0.1.0\" = 7
\"pydantic~>0.1.0\" = 8
\"pydantic-core\" = 1
"
    );

    // a-b, a_b, ab, prefixes, and case sensitivity
    let sep_input = "\
ab = 1
a_b = 2
a-b = 3
foo_ = 4
foo = 5
__ = 6
_ = 7
x86_64 = 8
X86_64 = 9
";
    // `_` and `-` are equal and sort ahead of alphanumerics; stable sort preserves source order `a_b` before `a-b`.
    assert_eq!(
        fmt_with(sep_input, &vs_cfg),
        "\
_ = 7
__ = 6
X86_64 = 9
a_b = 2
a-b = 3
ab = 1
foo = 5
foo_ = 4
x86_64 = 8
"
    );

    // Reverse source order of `a-b` and `a_b` stays stable
    assert_eq!(
        fmt_with("a-b = 1\na_b = 2\nab = 3\n", &vs_cfg),
        "a-b = 1\na_b = 2\nab = 3\n"
    );

    // Huge digit runs beyond u128 do not panic and sort numerically
    let huge_input = "\
v1000000000000000000000000000000000000000000000 = 1
v999999999999999999999999999999999999999999999 = 2
v0999999999999999999999999999999999999999999999 = 3
";
    assert_eq!(
        fmt_with(huge_input, &vs_cfg),
        "\
v0999999999999999999999999999999999999999999999 = 3
v999999999999999999999999999999999999999999999 = 2
v1000000000000000000000000000000000000000000000 = 1
"
    );
}

#[test]
fn sort_tables_sorts_nested_and_aot_groups_preserving_comments_and_keys() {
    let cfg = Config {
        sort_tables: true,
        sort_method: SortMethod::VersionSort,
        ..Config::default()
    };
    let input = "\
# root key stays
root = 1

# comment z
[z]
k2 = 1
k1 = 2

# comment z10
[z.item10]
x = 1

# comment z2
[z.item2]
x = 2

# comment m first
[[m]]
name = \"second\"

# comment m second
[[m]]
name = \"first\"

# comment a
[a]
b = 1
a = 2
";
    let expected = "\
# root key stays
root = 1

# comment a
[a]
b = 1
a = 2

# comment m first
[[m]]
name = \"second\"

# comment m second
[[m]]
name = \"first\"

# comment z
[z]
k2 = 1
k1 = 2

# comment z2
[z.item2]
x = 2

# comment z10
[z.item10]
x = 1
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn sort_keys_alone_does_not_reorder_tables() {
    let cfg = Config {
        sort_keys: true,
        ..Config::default()
    };
    let input = "\
[z]
b = 1
a = 2

[a]
d = 3
c = 4
";
    let expected = "\
[z]
a = 2
b = 1

[a]
c = 4
d = 3
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn disabled_table_stays_fixed_while_enabled_tables_sort() {
    let cfg = Config {
        sort_keys: true,
        sort_tables: true,
        ..Config::default()
    };
    let input = "\
[z]
k = 1

# toml-fmt: disable = [\"all\"]
[a]
b  =  2
a = 1

[m]
k = 3
";
    let expected = "\
[m]
k = 3

# toml-fmt: disable = [\"all\"]
[a]
b  =  2
a = 1

[z]
k = 1
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn sort_arrays_preserves_outer_comments_and_keeps_container_multiline() {
    let cfg = Config {
        sort_arrays: true,
        ..Config::default()
    };

    // Comment before a nested array.
    let nested = "a = [\n  # comment\n  [2, 1]\n]\n";
    let nested_expected = "a = [\n  # comment\n  [1, 2],\n]\n";
    let nested_out = fmt_with(nested, &cfg);
    assert_eq!(nested_out, nested_expected);
    assert_eq!(fmt_with(&nested_out, &cfg), nested_expected);

    // Trailing comment after a top-level array.
    let top = "a = [2, 1] # after\n";
    let top_expected = "a = [1, 2] # after\n";
    let top_out = fmt_with(top, &cfg);
    assert_eq!(top_out, top_expected);
    assert_eq!(fmt_with(&top_out, &cfg), top_expected);

    // Outer and inner comments together, with nested arrays reordering.
    let outer_and_inner = "\
a = [
  # about second
  [
    # inner 3
    3, # inline 3
    # inner 1
    1, # inline 1
  ], # after second
  # about first
  [
    # inner 2
    2,
    # inner 0
    0,
  ], # after first
]
";
    let expected = "\
a = [
  # about first
  [
    # inner 0
    0,
    # inner 2
    2,
  ], # after first
  # about second
  [
    # inner 1
    1, # inline 1
    # inner 3
    3, # inline 3
  ], # after second
]
";
    let out = fmt_with(outer_and_inner, &cfg);
    assert_eq!(out, expected);
    assert_eq!(fmt_with(&out, &cfg), expected);
}

#[test]
fn sort_arrays_and_inline_tables_move_container_comments_with_reordered_items() {
    let cfg = Config {
        sort_arrays: true,
        sort_inline_tables: true,
        ..Config::default()
    };

    let input = "\
items = [
  # note for z
  { b = 2, a = \"z\" }, # after z
  # note for a
  { b = 1, a = \"a\" }, # after a
]
";
    let expected = "\
items = [
  # note for a
  { a = \"a\", b = 1 }, # after a
  # note for z
  { a = \"z\", b = 2 }, # after z
]
";
    let out = fmt_with(input, &cfg);
    assert_eq!(out, expected);
    assert_eq!(fmt_with(&out, &cfg), expected);
}

#[test]
fn disabled_entry_stays_fixed_with_dotted_keys_and_subtables() {
    let cfg = Config {
        sort_keys: true,
        ..Config::default()
    };
    let input = "\
z = 1
# toml-fmt: disable = [\"all\"]
\"raw\" = 2
a = 3
b.y = 4
b.x = 5

[sec]
c = 6
";
    let expected = "\
a = 3
# toml-fmt: disable = [\"all\"]
\"raw\" = 2
b.x = 5
b.y = 4
z = 1

[sec]
c = 6
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn sort_arrays_supports_both_methods_scalars_nesting_and_comments() {
    let lex_cfg = Config {
        sort_arrays: true,
        sort_method: SortMethod::Lexicographic,
        ..Config::default()
    };
    let vs_cfg = Config {
        sort_arrays: true,
        sort_method: SortMethod::VersionSort,
        ..Config::default()
    };

    assert_eq!(
        fmt_with("a = [\"u256\", \"u8\", \"u16\"]\n", &lex_cfg),
        "a = [\"u16\", \"u256\", \"u8\"]\n"
    );
    assert_eq!(
        fmt_with("a = [\"u256\", \"u8\", \"u16\"]\n", &vs_cfg),
        "a = [\"u8\", \"u16\", \"u256\"]\n"
    );
    assert_eq!(
        fmt_with("a = [\"v1\", \"v00\", \"v01\", \"v0\"]\n", &vs_cfg),
        "a = [\"v00\", \"v0\", \"v01\", \"v1\"]\n"
    );
    assert_eq!(
        fmt_with(
            "a = [\"pydantic-core\", \"pydantic>=0.1.0\", \"pydantic\"]\n",
            &vs_cfg
        ),
        "a = [\"pydantic\", \"pydantic>=0.1.0\", \"pydantic-core\"]\n"
    );
    assert_eq!(
        fmt_with("a = [\"x86_64\", \"X86_64\"]\n", &vs_cfg),
        "a = [\"X86_64\", \"x86_64\"]\n"
    );

    // Numbers, booleans, dates compare by value when types match
    assert_eq!(
        fmt_with("n = [10, 2, -1, 1]\n", &lex_cfg),
        "n = [-1, 1, 2, 10]\n"
    );
    assert_eq!(
        fmt_with("f = [3.5, 1.2, 2.0]\n", &lex_cfg),
        "f = [1.2, 2.0, 3.5]\n"
    );
    assert_eq!(
        fmt_with("b = [true, false]\n", &lex_cfg),
        "b = [false, true]\n"
    );
    assert_eq!(
        fmt_with("d = [2026-01-02, 2025-12-31, 2026-01-01]\n", &lex_cfg),
        "d = [2025-12-31, 2026-01-01, 2026-01-02]\n"
    );

    // Nested arrays sort inner-to-outer
    assert_eq!(
        fmt_with("m = [[3, 1], [2, 1]]\n", &lex_cfg),
        "m = [[1, 2], [1, 3]]\n"
    );

    // Comments attached to moved elements (leading, inline, and footer)
    let commented = "\
tags = [
  # about zeta
  \"zeta\", # inline zeta
  # about alpha
  \"alpha\", # inline alpha
  # footer note
]
";
    let expected = "\
tags = [
  # about alpha
  \"alpha\", # inline alpha
  # about zeta
  \"zeta\", # inline zeta
  # footer note
]
";
    assert_eq!(fmt_with(commented, &lex_cfg), expected);

    // Default config leaves arrays untouched
    assert_eq!(
        fmt_with("a = [\"z\", \"a\"]\n", &Config::default()),
        "a = [\"z\", \"a\"]\n"
    );
}

#[test]
fn sort_inline_tables_supports_both_methods_nesting_and_comments() {
    let lex_cfg = Config {
        sort_inline_tables: true,
        sort_method: SortMethod::Lexicographic,
        ..Config::default()
    };
    let vs_cfg = Config {
        sort_inline_tables: true,
        sort_method: SortMethod::VersionSort,
        ..Config::default()
    };

    assert_eq!(
        fmt_with("t = { u256 = 1, u8 = 2, u16 = 3 }\n", &lex_cfg),
        "t = { u16 = 3, u256 = 1, u8 = 2 }\n"
    );
    assert_eq!(
        fmt_with("t = { u256 = 1, u8 = 2, u16 = 3 }\n", &vs_cfg),
        "t = { u8 = 2, u16 = 3, u256 = 1 }\n"
    );

    // Nested inline tables and inline tables inside arrays
    assert_eq!(
        fmt_with("arr = [{ z = { b = 1, a = 2 }, a = 3 }]\n", &lex_cfg),
        "arr = [{ a = 3, z = { a = 2, b = 1 } }]\n"
    );

    // Multiline inline table preserves leading, inline, and footer comments
    let commented = "\
t = {
  # about z
  z = 1, # inline z
  # about a
  a = 2, # inline a
  # footer note
}
";
    let expected = "\
t = {
  # about a
  a = 2, # inline a
  # about z
  z = 1, # inline z
  # footer note
}
";
    assert_eq!(fmt_with(commented, &lex_cfg), expected);

    // Default config leaves inline tables untouched
    assert_eq!(
        fmt_with("t = { z = 1, a = 2 }\n", &Config::default()),
        "t = { z = 1, a = 2 }\n"
    );
}

#[test]
fn sort_arrays_compares_datetimes_by_value_across_delimiters_and_offsets() {
    let cfg = Config {
        sort_arrays: true,
        ..Config::default()
    };

    // Space vs T delimiter: 10:00:00Z is earlier than 12:00:00Z even though ' ' < 'T'.
    assert_eq!(
        fmt_with("d = [2026-01-01 12:00:00Z, 2026-01-01T10:00:00Z]\n", &cfg),
        "d = [2026-01-01T10:00:00Z, 2026-01-01 12:00:00Z]\n"
    );

    // Timezone offsets: 10:00:00+02:00 (08:00Z) < 09:00:00Z < 05:00:00-05:00 (10:00Z).
    assert_eq!(
        fmt_with(
            "d = [2026-01-01T05:00:00-05:00, 2026-01-01T09:00:00Z, 2026-01-01T10:00:00+02:00]\n",
            &cfg
        ),
        "d = [2026-01-01T10:00:00+02:00, 2026-01-01T09:00:00Z, 2026-01-01T05:00:00-05:00]\n"
    );

    // Local datetimes across space vs T delimiter.
    assert_eq!(
        fmt_with("d = [2026-01-01 12:00:00, 2026-01-01T08:00:00]\n", &cfg),
        "d = [2026-01-01T08:00:00, 2026-01-01 12:00:00]\n"
    );

    // Local times including v1.1.0 optional seconds and fractional seconds.
    assert_eq!(
        fmt_with("t = [10:30:00, 08:30:00.5, 08:30]\n", &cfg),
        "t = [08:30, 08:30:00.5, 10:30:00]\n"
    );
}

#[test]
fn sort_arrays_cross_type_values_use_strict_transitive_order() {
    let cfg = Config {
        sort_arrays: true,
        ..Config::default()
    };

    // Previously Integer(10) < Float(2.0) < Integer(3) < Integer(10) formed a cycle.
    let numbers = "a = [10, 2.0, 3, 2, -1.5, nan]\n";
    assert_eq!(fmt_with(numbers, &cfg), "a = [-1.5, 2, 2.0, 3, 10, nan]\n");

    // Verify all 6 permutations produce the exact same sorted result.
    let perms = [
        "[10, 2.0, 3]",
        "[10, 3, 2.0]",
        "[2.0, 10, 3]",
        "[2.0, 3, 10]",
        "[3, 10, 2.0]",
        "[3, 2.0, 10]",
    ];
    for p in perms {
        assert_eq!(fmt_with(&format!("a = {p}\n"), &cfg), "a = [2.0, 3, 10]\n");
    }

    // Distinct scalar kinds follow deterministic transitive order:
    // Boolean < Number (Integer/Float) < Datetime < String.
    let mixed = "a = [\"alpha\", 2026-01-01, 10, true, 2.5, false, \"beta\"]\n";
    assert_eq!(
        fmt_with(mixed, &cfg),
        "a = [false, true, 2.5, 10, 2026-01-01, \"alpha\", \"beta\"]\n"
    );
}

#[test]
fn partial_disabled_sort_tables_keeps_table_fixed_and_still_sorts_its_keys() {
    let cfg = Config {
        sort_keys: true,
        sort_tables: true,
        ..Config::default()
    };
    let input = "\
[z]
k = 1

# toml-fmt: disable = [\"sort_tables\"]
[a]
b = 2
a = 1

[m]
k = 3
";
    let expected = "\
[m]
k = 3

# toml-fmt: disable = [\"sort_tables\"]
[a]
a = 1
b = 2

[z]
k = 1
";
    assert_eq!(fmt_with(input, &cfg), expected);
}
