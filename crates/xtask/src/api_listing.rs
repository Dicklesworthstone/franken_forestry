//! `xtask api-listing` (BD-059, LEAD DECISION B3D-WP-01b-18): deterministic M0 public-API listing
//! and SHA-256 freeze check from the pinned toolchain's rustdoc JSON.
//!
//! Format: one UTF-8 line per public item reachable from the crate root,
//! `<kind> <path> <signature>`, where `kind` is one of `fn`, `struct`, `enum`, `trait`, `type`,
//! `const`, `static`, `macro`, `mod`, whitespace in `<signature>` is collapsed to single spaces,
//! all doc text is dropped, lines are sorted bytewise and LF-terminated, and the digest is
//! lowercase SHA-256 hex computed via [`crate::sha256`] (no forestry crate dependency).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::p8::{self, Value};
use crate::{contracts, sha256};

/// Default M0 WP-01 crates verified by `xtask api-listing --check` (BD-059).
pub const DEFAULT_CHECK_CRATES: [&str; 2] = ["fforest-core", "fforest-claim"];

/// Verification failure exit code (§S10).
pub const EXIT_MISMATCH: u8 = 8;

/// I/O or tool failure exit code.
pub const EXIT_IO: u8 = 5;

pub const USAGE: &str = "usage:
  xtask api-listing <crate> [--root <dir>] [--json-file <path>] [--target-dir <dir>] [--digest]
  xtask api-listing --check [--root <dir>] [--target-dir <dir>] [<crate>...]";

/// All nine B3D-WP-01b-18 public item kinds.
pub const VALID_KINDS: [&str; 9] = [
    "fn", "struct", "enum", "trait", "type", "const", "static", "macro", "mod",
];

struct DocContext<'a> {
    index: &'a BTreeMap<String, Value>,
    paths: &'a BTreeMap<String, Value>,
}

/// Extract the deterministic B3D-WP-01b-18 API listing bytes from a rustdoc JSON payload.
pub fn extract_listing(rustdoc_json: &[u8]) -> Result<Vec<u8>, String> {
    let root_val = p8::parse_lenient(rustdoc_json)
        .map_err(|e| format!("api-listing: malformed rustdoc JSON: {e}"))?;
    let root_id = id_key(root_val.get("root"))
        .ok_or_else(|| "api-listing: rustdoc JSON missing `root` id".to_owned())?;
    let index = root_val
        .get("index")
        .and_then(Value::as_object)
        .ok_or_else(|| "api-listing: rustdoc JSON missing `index` object".to_owned())?;
    let paths = root_val
        .get("paths")
        .and_then(Value::as_object)
        .ok_or_else(|| "api-listing: rustdoc JSON missing `paths` object".to_owned())?;

    let root_item = index
        .get(&root_id)
        .ok_or_else(|| format!("api-listing: root item `{root_id}` not found in `index`"))?;
    let crate_name = root_item
        .get("name")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "api-listing: root module has no crate name".to_owned())?;

    let ctx = DocContext { index, paths };
    let mut visited: BTreeSet<(String, String)> = BTreeSet::new();
    let mut lines: Vec<String> = Vec::new();

    walk_module(&ctx, &root_id, root_item, crate_name, &mut visited, &mut lines);

    lines.sort();
    lines.dedup();

    let mut out = String::new();
    for line in lines {
        out.push_str(&line);
        out.push('\n');
    }
    Ok(out.into_bytes())
}

/// Lowercase 64-char SHA-256 hex digest of listing bytes via xtask's standalone SHA-256.
pub fn listing_digest(listing_bytes: &[u8]) -> String {
    sha256::hex(listing_bytes)
}

fn id_key(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::Int(i) => Some(i.to_string()),
        Value::Str(s) => Some(s.clone()),
        _ => None,
    }
}

fn is_public(item: &Value) -> bool {
    item.get("visibility").and_then(Value::as_str) == Some("public")
}

fn collapse_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, word) in s.split_whitespace().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

fn push_line(lines: &mut Vec<String>, kind: &str, path: &str, sig: &str) {
    debug_assert!(VALID_KINDS.contains(&kind), "invalid kind `{kind}`");
    let clean_sig = collapse_ws(sig);
    lines.push(format!("{kind} {path} {clean_sig}"));
}

fn walk_module(
    ctx: &DocContext<'_>,
    mod_id: &str,
    mod_item: &Value,
    mod_path: &str,
    visited: &mut BTreeSet<(String, String)>,
    lines: &mut Vec<String>,
) {
    if !visited.insert((format!("mod:{mod_path}"), mod_id.to_owned())) {
        return;
    }
    let Some(items) = mod_item
        .get("inner")
        .and_then(|v| v.get("module"))
        .and_then(|v| v.get("items"))
        .and_then(Value::as_array)
    else {
        return;
    };

    for child_id_val in items {
        let Some(child_id) = id_key(Some(child_id_val)) else {
            continue;
        };
        let Some(child) = ctx.index.get(&child_id) else {
            continue;
        };
        if !is_public(child) {
            continue;
        }
        let Some(inner) = child.get("inner").and_then(Value::as_object) else {
            continue;
        };
        if let Some(u) = inner.get("use") {
            walk_use(ctx, u, mod_path, visited, lines);
            continue;
        }
        let Some(name) = child.get("name").and_then(Value::as_str) else {
            continue;
        };
        let full_path = format!("{mod_path}::{name}");
        emit_item(ctx, &child_id, child, &full_path, name, visited, lines);
    }
}

fn walk_use(
    ctx: &DocContext<'_>,
    u: &Value,
    mod_path: &str,
    visited: &mut BTreeSet<(String, String)>,
    lines: &mut Vec<String>,
) {
    let is_glob = u.get("is_glob").and_then(Value::as_bool).unwrap_or(false);
    let Some(target_id) = id_key(u.get("id")) else {
        return;
    };

    if is_glob {
        if let Some(target) = ctx.index.get(&target_id)
            && target.get("inner").and_then(|v| v.get("module")).is_some()
        {
            walk_module(ctx, &target_id, target, mod_path, visited, lines);
        }
        return;
    }

    let Some(alias_name) = u.get("name").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
        return;
    };
    let full_path = format!("{mod_path}::{alias_name}");

    if let Some(target) = ctx.index.get(&target_id) {
        emit_item(ctx, &target_id, target, &full_path, alias_name, visited, lines);
    } else if let Some(path_summary) = ctx.paths.get(&target_id)
        && let Some(kind) = map_summary_kind(path_summary.get("kind").and_then(Value::as_str))
    {
        let target_path = path_summary
            .get("path")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join("::")
            })
            .filter(|s| !s.is_empty())
            .or_else(|| u.get("source").and_then(Value::as_str).map(str::to_owned))
            .unwrap_or_else(|| alias_name.to_owned());
        push_line(lines, kind, &full_path, &format!("reexport {target_path}"));
    }
}

fn map_summary_kind(raw: Option<&str>) -> Option<&'static str> {
    match raw? {
        "module" => Some("mod"),
        "function" => Some("fn"),
        "struct" => Some("struct"),
        "enum" => Some("enum"),
        "trait" => Some("trait"),
        "type_alias" => Some("type"),
        "constant" => Some("const"),
        "static" => Some("static"),
        "macro" | "proc_macro" | "proc_attribute" | "proc_derive" => Some("macro"),
        _ => None,
    }
}

fn emit_item(
    ctx: &DocContext<'_>,
    item_id: &str,
    item: &Value,
    full_path: &str,
    export_name: &str,
    visited: &mut BTreeSet<(String, String)>,
    lines: &mut Vec<String>,
) {
    if !visited.insert((full_path.to_owned(), item_id.to_owned())) {
        return;
    }
    let Some(inner) = item.get("inner").and_then(Value::as_object) else {
        return;
    };

    if inner.contains_key("module") {
        push_line(lines, "mod", full_path, &format!("mod {export_name}"));
        walk_module(ctx, item_id, item, full_path, visited, lines);
    } else if let Some(st) = inner.get("struct") {
        let sig = render_struct(ctx, item, st);
        push_line(lines, "struct", full_path, &sig);
        emit_inherent_impls(ctx, st.get("impls"), full_path, lines);
    } else if let Some(en) = inner.get("enum") {
        let sig = render_enum(ctx, item, en);
        push_line(lines, "enum", full_path, &sig);
        emit_inherent_impls(ctx, en.get("impls"), full_path, lines);
    } else if let Some(tr) = inner.get("trait") {
        let sig = render_trait(ctx, tr);
        push_line(lines, "trait", full_path, &sig);
        emit_trait_items(ctx, tr.get("items"), full_path, lines);
    } else if let Some(f) = inner.get("function") {
        let sig = render_function(ctx, f);
        push_line(lines, "fn", full_path, &sig);
    } else if let Some(ta) = inner.get("type_alias") {
        let sig = render_type_alias(ctx, ta);
        push_line(lines, "type", full_path, &sig);
    } else if let Some(c) = inner.get("constant") {
        let ty = c
            .get("type")
            .map(|t| render_type(ctx, t))
            .unwrap_or_else(|| "_".to_owned());
        push_line(lines, "const", full_path, &format!("const: {ty}"));
    } else if let Some(s) = inner.get("static") {
        let sig = render_static(ctx, s);
        push_line(lines, "static", full_path, &sig);
    } else if let Some(m) = inner.get("macro") {
        let body = m.as_str().unwrap_or("macro_rules!");
        push_line(lines, "macro", full_path, body);
    } else if let Some(pm) = inner.get("proc_macro") {
        let kind = pm.get("kind").and_then(Value::as_str).unwrap_or("bang");
        push_line(lines, "macro", full_path, &format!("proc_macro({kind})"));
    }
}

fn emit_inherent_impls(
    ctx: &DocContext<'_>,
    impls_val: Option<&Value>,
    type_path: &str,
    lines: &mut Vec<String>,
) {
    let Some(impl_ids) = impls_val.and_then(Value::as_array) else {
        return;
    };
    for impl_id_val in impl_ids {
        let Some(impl_id) = id_key(Some(impl_id_val)) else {
            continue;
        };
        let Some(impl_item) = ctx.index.get(&impl_id) else {
            continue;
        };
        let Some(imp) = impl_item.get("inner").and_then(|v| v.get("impl")) else {
            continue;
        };
        // Only inherent impls (`trait` is null and not synthetic/blanket).
        if !matches!(imp.get("trait"), None | Some(Value::Null)) {
            continue;
        }
        if imp.get("is_synthetic").and_then(Value::as_bool).unwrap_or(false) {
            continue;
        }
        let impl_prefix = render_impl_prefix(ctx, imp);
        let Some(items) = imp.get("items").and_then(Value::as_array) else {
            continue;
        };
        for assoc_id_val in items {
            let Some(assoc_id) = id_key(Some(assoc_id_val)) else {
                continue;
            };
            let Some(assoc) = ctx.index.get(&assoc_id) else {
                continue;
            };
            if !is_public(assoc) {
                continue;
            }
            let Some(name) = assoc.get("name").and_then(Value::as_str) else {
                continue;
            };
            let member_path = format!("{type_path}::{name}");
            let Some(inner) = assoc.get("inner").and_then(Value::as_object) else {
                continue;
            };
            if let Some(f) = inner.get("function") {
                let sig = render_function(ctx, f);
                push_line(lines, "fn", &member_path, &format!("{impl_prefix}{sig}"));
            } else if let Some(ac) = inner.get("assoc_const") {
                let ty = ac
                    .get("type")
                    .map(|t| render_type(ctx, t))
                    .unwrap_or_else(|| "_".to_owned());
                push_line(
                    lines,
                    "const",
                    &member_path,
                    &format!("{impl_prefix}const: {ty}"),
                );
            } else if let Some(at) = inner.get("assoc_type") {
                let sig = render_assoc_type(ctx, at);
                push_line(lines, "type", &member_path, &format!("{impl_prefix}{sig}"));
            }
        }
    }
}

fn emit_trait_items(
    ctx: &DocContext<'_>,
    items_val: Option<&Value>,
    trait_path: &str,
    lines: &mut Vec<String>,
) {
    let Some(item_ids) = items_val.and_then(Value::as_array) else {
        return;
    };
    for id_val in item_ids {
        let Some(id) = id_key(Some(id_val)) else {
            continue;
        };
        let Some(member) = ctx.index.get(&id) else {
            continue;
        };
        let Some(name) = member.get("name").and_then(Value::as_str) else {
            continue;
        };
        let member_path = format!("{trait_path}::{name}");
        let Some(inner) = member.get("inner").and_then(Value::as_object) else {
            continue;
        };
        if let Some(f) = inner.get("function") {
            let sig = render_function(ctx, f);
            push_line(lines, "fn", &member_path, &sig);
        } else if let Some(ac) = inner.get("assoc_const") {
            let ty = ac
                .get("type")
                .map(|t| render_type(ctx, t))
                .unwrap_or_else(|| "_".to_owned());
            push_line(lines, "const", &member_path, &format!("const: {ty}"));
        } else if let Some(at) = inner.get("assoc_type") {
            let sig = render_assoc_type(ctx, at);
            push_line(lines, "type", &member_path, &sig);
        }
    }
}

fn has_non_exhaustive(item: &Value) -> bool {
    item.get("attrs")
        .and_then(Value::as_array)
        .is_some_and(|attrs| {
            attrs.iter().any(|a| match a {
                Value::Str(s) => s.contains("non_exhaustive"),
                Value::Object(m) => m.contains_key("non_exhaustive"),
                _ => false,
            })
        })
}

fn render_impl_prefix(ctx: &DocContext<'_>, imp: &Value) -> String {
    let (params, where_clause) = render_generics(ctx, imp.get("generics"));
    let for_ty = imp
        .get("for")
        .map(|t| render_type(ctx, t))
        .unwrap_or_default();
    let mut parts = Vec::new();
    if !params.is_empty() || !where_clause.is_empty() || for_ty.contains('<') {
        let mut s = format!("impl{params}");
        if !for_ty.is_empty() {
            s.push(' ');
            s.push_str(&for_ty);
        }
        if !where_clause.is_empty() {
            s.push(' ');
            s.push_str(&where_clause);
        }
        s.push_str(" :: ");
        parts.push(s);
    }
    parts.concat()
}

fn render_struct(ctx: &DocContext<'_>, item: &Value, st: &Value) -> String {
    let (params, where_clause) = render_generics(ctx, st.get("generics"));
    let mut out = String::new();
    if has_non_exhaustive(item) {
        out.push_str("#[non_exhaustive] ");
    }
    out.push_str("struct");
    out.push_str(&params);
    match st.get("kind") {
        Some(Value::Str(k)) if k == "unit" => {
            if !where_clause.is_empty() {
                out.push(' ');
                out.push_str(&where_clause);
            }
            out.push(';');
        }
        Some(Value::Object(m)) if m.contains_key("tuple") => {
            let elems = m
                .get("tuple")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .map(|f| match id_key(Some(f)) {
                            Some(fid) => ctx
                                .index
                                .get(&fid)
                                .filter(|fi| is_public(fi))
                                .and_then(|fi| fi.get("inner")?.get("struct_field"))
                                .map(|ty| format!("pub {}", render_type(ctx, ty)))
                                .unwrap_or_else(|| "_".to_owned()),
                            None => "_".to_owned(),
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            out.push('(');
            out.push_str(&elems);
            out.push(')');
            if !where_clause.is_empty() {
                out.push(' ');
                out.push_str(&where_clause);
            }
            out.push(';');
        }
        Some(Value::Object(m)) if m.contains_key("plain") => {
            if !where_clause.is_empty() {
                out.push(' ');
                out.push_str(&where_clause);
            }
            let plain = &m["plain"];
            let mut fields_rendered = Vec::new();
            if let Some(fids) = plain.get("fields").and_then(Value::as_array) {
                for fid_val in fids {
                    if let Some(fid) = id_key(Some(fid_val))
                        && let Some(fitem) = ctx.index.get(&fid)
                        && is_public(fitem)
                        && let Some(fname) = fitem.get("name").and_then(Value::as_str)
                        && let Some(fty) = fitem.get("inner").and_then(|v| v.get("struct_field"))
                    {
                        fields_rendered.push(format!("pub {fname}: {}", render_type(ctx, fty)));
                    }
                }
            }
            if plain
                .get("has_stripped_fields")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                fields_rendered.push("..".to_owned());
            }
            if fields_rendered.is_empty() {
                out.push_str(" {}");
            } else {
                out.push_str(" { ");
                out.push_str(&fields_rendered.join(", "));
                out.push_str(" }");
            }
        }
        _ => {
            if !where_clause.is_empty() {
                out.push(' ');
                out.push_str(&where_clause);
            }
            out.push(';');
        }
    }
    out
}

fn render_enum(ctx: &DocContext<'_>, item: &Value, en: &Value) -> String {
    let (params, where_clause) = render_generics(ctx, en.get("generics"));
    let mut out = String::new();
    if has_non_exhaustive(item) {
        out.push_str("#[non_exhaustive] ");
    }
    out.push_str("enum");
    out.push_str(&params);
    if !where_clause.is_empty() {
        out.push(' ');
        out.push_str(&where_clause);
    }
    let mut vars = Vec::new();
    if let Some(vids) = en.get("variants").and_then(Value::as_array) {
        for vid_val in vids {
            let Some(vid) = id_key(Some(vid_val)) else {
                continue;
            };
            let Some(vitem) = ctx.index.get(&vid) else {
                continue;
            };
            let Some(vname) = vitem.get("name").and_then(Value::as_str) else {
                continue;
            };
            let Some(var) = vitem.get("inner").and_then(|v| v.get("variant")) else {
                continue;
            };
            let mut vstr = String::new();
            if has_non_exhaustive(vitem) {
                vstr.push_str("#[non_exhaustive] ");
            }
            vstr.push_str(vname);
            match var.get("kind") {
                Some(Value::Str(k)) if k == "plain" => {}
                Some(Value::Object(m)) if m.contains_key("tuple") => {
                    let elems = m
                        .get("tuple")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .map(|f| match id_key(Some(f)) {
                                    Some(fid) => ctx
                                        .index
                                        .get(&fid)
                                        .and_then(|fi| fi.get("inner")?.get("struct_field"))
                                        .map(|ty| render_type(ctx, ty))
                                        .unwrap_or_else(|| "_".to_owned()),
                                    None => "_".to_owned(),
                                })
                                .collect::<Vec<_>>()
                                .join(", ")
                        })
                        .unwrap_or_default();
                    vstr.push('(');
                    vstr.push_str(&elems);
                    vstr.push(')');
                }
                Some(Value::Object(m)) if m.contains_key("struct") => {
                    let st = &m["struct"];
                    let mut fields = Vec::new();
                    if let Some(fids) = st.get("fields").and_then(Value::as_array) {
                        for fid_val in fids {
                            if let Some(fid) = id_key(Some(fid_val))
                                && let Some(fitem) = ctx.index.get(&fid)
                                && let Some(fname) = fitem.get("name").and_then(Value::as_str)
                                && let Some(fty) =
                                    fitem.get("inner").and_then(|v| v.get("struct_field"))
                            {
                                fields.push(format!("{fname}: {}", render_type(ctx, fty)));
                            }
                        }
                    }
                    if st
                        .get("has_stripped_fields")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                    {
                        fields.push("..".to_owned());
                    }
                    vstr.push_str(" { ");
                    vstr.push_str(&fields.join(", "));
                    vstr.push_str(" }");
                }
                _ => {}
            }
            if let Some(disc) = var.get("discriminant").and_then(Value::as_object)
                && let Some(val) = disc
                    .get("value")
                    .or_else(|| disc.get("expr"))
                    .and_then(Value::as_str)
            {
                vstr.push_str(" = ");
                vstr.push_str(val);
            }
            vars.push(vstr);
        }
    }
    if en
        .get("has_stripped_variants")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        vars.push("..".to_owned());
    }
    if vars.is_empty() {
        out.push_str(" {}");
    } else {
        out.push_str(" { ");
        out.push_str(&vars.join(", "));
        out.push_str(" }");
    }
    out
}

fn render_trait(ctx: &DocContext<'_>, tr: &Value) -> String {
    let mut out = String::new();
    if tr.get("is_unsafe").and_then(Value::as_bool).unwrap_or(false) {
        out.push_str("unsafe ");
    }
    if tr.get("is_auto").and_then(Value::as_bool).unwrap_or(false) {
        out.push_str("auto ");
    }
    let (params, where_clause) = render_generics(ctx, tr.get("generics"));
    out.push_str("trait");
    out.push_str(&params);
    if let Some(bounds) = tr.get("bounds").and_then(Value::as_array) {
        let rendered = render_bounds(ctx, bounds);
        if !rendered.is_empty() {
            out.push_str(": ");
            out.push_str(&rendered);
        }
    }
    if !where_clause.is_empty() {
        out.push(' ');
        out.push_str(&where_clause);
    }
    out
}

fn render_function(ctx: &DocContext<'_>, f: &Value) -> String {
    let mut out = String::new();
    if let Some(header) = f.get("header") {
        render_header(header, &mut out);
    }
    out.push_str("fn");
    let (params, where_clause) = render_generics(ctx, f.get("generics"));
    out.push_str(&params);
    out.push('(');
    if let Some(sig) = f.get("sig") {
        let mut args = Vec::new();
        if let Some(inputs) = sig.get("inputs").and_then(Value::as_array) {
            for pair in inputs {
                if let Some(arr) = pair.as_array()
                    && arr.len() == 2
                {
                    let pname = arr[0].as_str().unwrap_or("_");
                    let pty = &arr[1];
                    args.push(render_fn_param(ctx, pname, pty));
                }
            }
        }
        if sig
            .get("is_c_variadic")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            args.push("...".to_owned());
        }
        out.push_str(&args.join(", "));
        out.push(')');
        if let Some(ret) = sig.get("output")
            && !matches!(ret, Value::Null)
        {
            out.push_str(" -> ");
            out.push_str(&render_type(ctx, ret));
        }
    } else {
        out.push(')');
    }
    if !where_clause.is_empty() {
        out.push(' ');
        out.push_str(&where_clause);
    }
    out
}

fn render_fn_param(ctx: &DocContext<'_>, name: &str, ty: &Value) -> String {
    if name == "self" {
        if ty.get("generic").and_then(Value::as_str) == Some("Self") {
            return "self".to_owned();
        }
        if let Some(br) = ty.get("borrowed_ref")
            && br.get("type").and_then(|v| v.get("generic")).and_then(Value::as_str) == Some("Self")
        {
            let lt = br.get("lifetime").and_then(Value::as_str);
            let is_mut = br.get("is_mutable").and_then(Value::as_bool).unwrap_or(false);
            let mut s = "&".to_owned();
            if let Some(l) = lt {
                s.push_str(l);
                s.push(' ');
            }
            if is_mut {
                s.push_str("mut ");
            }
            s.push_str("self");
            return s;
        }
    }
    format!("{name}: {}", render_type(ctx, ty))
}

fn render_header(header: &Value, out: &mut String) {
    if header
        .get("is_const")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        out.push_str("const ");
    }
    if header
        .get("is_async")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        out.push_str("async ");
    }
    if header
        .get("is_unsafe")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        out.push_str("unsafe ");
    }
    match header.get("abi") {
        None | Some(Value::Null) => {}
        Some(Value::Str(s)) if s == "Rust" => {}
        Some(Value::Str(s)) => {
            out.push_str("extern \"");
            out.push_str(s);
            out.push_str("\" ");
        }
        Some(Value::Object(m)) => {
            if let Some((k, _)) = m.iter().next() {
                out.push_str("extern \"");
                out.push_str(k);
                out.push_str("\" ");
            }
        }
        _ => {}
    }
}

fn render_type_alias(ctx: &DocContext<'_>, ta: &Value) -> String {
    let (params, where_clause) = render_generics(ctx, ta.get("generics"));
    let rhs = ta
        .get("type")
        .map(|t| render_type(ctx, t))
        .unwrap_or_else(|| "_".to_owned());
    let mut out = format!("type{params}");
    if !where_clause.is_empty() {
        out.push(' ');
        out.push_str(&where_clause);
    }
    out.push_str(" = ");
    out.push_str(&rhs);
    out
}

fn render_assoc_type(ctx: &DocContext<'_>, at: &Value) -> String {
    let (params, where_clause) = render_generics(ctx, at.get("generics"));
    let mut out = format!("type{params}");
    if let Some(bounds) = at.get("bounds").and_then(Value::as_array) {
        let rendered = render_bounds(ctx, bounds);
        if !rendered.is_empty() {
            out.push_str(": ");
            out.push_str(&rendered);
        }
    }
    if !where_clause.is_empty() {
        out.push(' ');
        out.push_str(&where_clause);
    }
    if let Some(ty) = at.get("type")
        && !matches!(ty, Value::Null)
    {
        out.push_str(" = ");
        out.push_str(&render_type(ctx, ty));
    }
    out
}

fn render_static(ctx: &DocContext<'_>, s: &Value) -> String {
    let mut out = String::new();
    if s.get("is_unsafe").and_then(Value::as_bool).unwrap_or(false) {
        out.push_str("unsafe ");
    }
    out.push_str("static");
    if s.get("is_mutable").and_then(Value::as_bool).unwrap_or(false) {
        out.push_str(" mut");
    }
    let ty = s
        .get("type")
        .map(|t| render_type(ctx, t))
        .unwrap_or_else(|| "_".to_owned());
    out.push_str(": ");
    out.push_str(&ty);
    out
}

fn render_generics(ctx: &DocContext<'_>, gen_val: Option<&Value>) -> (String, String) {
    let Some(g) = gen_val else {
        return (String::new(), String::new());
    };
    let mut rendered_params = Vec::new();
    if let Some(params) = g.get("params").and_then(Value::as_array) {
        for p in params {
            if let Some(s) = render_generic_param(ctx, p) {
                rendered_params.push(s);
            }
        }
    }
    let params_str = if rendered_params.is_empty() {
        String::new()
    } else {
        format!("<{}>", rendered_params.join(", "))
    };

    let mut preds = Vec::new();
    if let Some(wps) = g.get("where_predicates").and_then(Value::as_array) {
        for wp in wps {
            if let Some(s) = render_where_predicate(ctx, wp) {
                preds.push(s);
            }
        }
    }
    let where_str = if preds.is_empty() {
        String::new()
    } else {
        format!("where {}", preds.join(", "))
    };
    (params_str, where_str)
}

fn render_generic_param(ctx: &DocContext<'_>, p: &Value) -> Option<String> {
    let name = p.get("name").and_then(Value::as_str)?;
    let kind = p.get("kind").and_then(Value::as_object)?;
    if let Some(lt) = kind.get("lifetime") {
        let mut s = name.to_owned();
        if let Some(outlives) = lt.get("outlives").and_then(Value::as_array) {
            let ls: Vec<&str> = outlives.iter().filter_map(Value::as_str).collect();
            if !ls.is_empty() {
                s.push_str(": ");
                s.push_str(&ls.join(" + "));
            }
        }
        return Some(s);
    }
    if let Some(tp) = kind.get("type") {
        if tp
            .get("is_synthetic")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            return None;
        }
        let mut s = name.to_owned();
        if let Some(bounds) = tp.get("bounds").and_then(Value::as_array) {
            let b = render_bounds(ctx, bounds);
            if !b.is_empty() {
                s.push_str(": ");
                s.push_str(&b);
            }
        }
        if let Some(def) = tp.get("default")
            && !matches!(def, Value::Null)
        {
            s.push_str(" = ");
            s.push_str(&render_type(ctx, def));
        }
        return Some(s);
    }
    if let Some(cp) = kind.get("const") {
        let ty = cp
            .get("type")
            .map(|t| render_type(ctx, t))
            .unwrap_or_else(|| "_".to_owned());
        let mut s = format!("const {name}: {ty}");
        if let Some(def) = cp.get("default").and_then(Value::as_str) {
            s.push_str(" = ");
            s.push_str(def);
        }
        return Some(s);
    }
    Some(name.to_owned())
}

fn render_hrtb(ctx: &DocContext<'_>, gparams: Option<&Value>) -> String {
    let Some(arr) = gparams.and_then(Value::as_array) else {
        return String::new();
    };
    let ps: Vec<String> = arr
        .iter()
        .filter_map(|p| render_generic_param(ctx, p))
        .collect();
    if ps.is_empty() {
        String::new()
    } else {
        format!("for<{}> ", ps.join(", "))
    }
}

fn render_where_predicate(ctx: &DocContext<'_>, wp: &Value) -> Option<String> {
    let obj = wp.as_object()?;
    if let Some(bp) = obj.get("bound_predicate") {
        let hrtb = render_hrtb(ctx, bp.get("generic_params"));
        let ty = bp
            .get("type")
            .map(|t| render_type(ctx, t))
            .unwrap_or_else(|| "_".to_owned());
        let bounds = bp
            .get("bounds")
            .and_then(Value::as_array)
            .map(|b| render_bounds(ctx, b))
            .unwrap_or_default();
        return Some(format!("{hrtb}{ty}: {bounds}"));
    }
    if let Some(rp) = obj.get("region_predicate") {
        let lt = rp.get("lifetime").and_then(Value::as_str).unwrap_or("'_");
        let bounds = rp
            .get("bounds")
            .and_then(Value::as_array)
            .map(|b| render_bounds(ctx, b))
            .unwrap_or_default();
        return Some(format!("{lt}: {bounds}"));
    }
    if let Some(ep) = obj.get("eq_predicate") {
        let lhs = ep
            .get("lhs")
            .map(|t| render_type(ctx, t))
            .unwrap_or_else(|| "_".to_owned());
        let rhs = ep
            .get("rhs")
            .map(|t| render_term(ctx, t))
            .unwrap_or_else(|| "_".to_owned());
        return Some(format!("{lhs} = {rhs}"));
    }
    None
}

fn render_bounds(ctx: &DocContext<'_>, bounds: &[Value]) -> String {
    let mut out = Vec::new();
    for b in bounds {
        if let Some(s) = render_bound(ctx, b) {
            out.push(s);
        }
    }
    out.join(" + ")
}

fn render_bound(ctx: &DocContext<'_>, b: &Value) -> Option<String> {
    let obj = b.as_object()?;
    if let Some(tb) = obj.get("trait_bound") {
        let hrtb = render_hrtb(ctx, tb.get("generic_params"));
        let modifier = match tb.get("modifier").and_then(Value::as_str) {
            Some("maybe") => "?",
            Some("maybe_const") => "~const ",
            _ => "",
        };
        let tr = tb
            .get("trait")
            .map(|p| render_path(ctx, p))
            .unwrap_or_else(|| "_".to_owned());
        return Some(format!("{hrtb}{modifier}{tr}"));
    }
    if let Some(lt) = obj.get("outlives").and_then(Value::as_str) {
        return Some(lt.to_owned());
    }
    if let Some(use_args) = obj.get("use").and_then(Value::as_array) {
        let args: Vec<&str> = use_args.iter().filter_map(Value::as_str).collect();
        return Some(format!("use<{}>", args.join(", ")));
    }
    None
}

fn render_path(ctx: &DocContext<'_>, path_obj: &Value) -> String {
    let base = id_key(path_obj.get("id"))
        .and_then(|id| ctx.paths.get(&id))
        .and_then(|s| s.get("path"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join("::")
        })
        .filter(|s| !s.is_empty())
        .or_else(|| {
            path_obj
                .get("path")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "_".to_owned());

    let args = path_obj
        .get("args")
        .filter(|v| !matches!(v, Value::Null))
        .map(|a| render_generic_args(ctx, a))
        .unwrap_or_default();
    format!("{base}{args}")
}

fn render_generic_args(ctx: &DocContext<'_>, args_val: &Value) -> String {
    let Some(obj) = args_val.as_object() else {
        return String::new();
    };
    if let Some(ab) = obj.get("angle_bracketed") {
        let mut items = Vec::new();
        if let Some(args) = ab.get("args").and_then(Value::as_array) {
            for a in args {
                items.push(render_generic_arg(ctx, a));
            }
        }
        if let Some(constraints) = ab.get("constraints").and_then(Value::as_array) {
            for c in constraints {
                if let Some(s) = render_assoc_constraint(ctx, c) {
                    items.push(s);
                }
            }
        }
        if items.is_empty() {
            return String::new();
        }
        return format!("<{}>", items.join(", "));
    }
    if let Some(par) = obj.get("parenthesized") {
        let inputs = par
            .get("inputs")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|t| render_type(ctx, t))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let mut s = format!("({inputs})");
        if let Some(ret) = par.get("output")
            && !matches!(ret, Value::Null)
        {
            s.push_str(" -> ");
            s.push_str(&render_type(ctx, ret));
        }
        return s;
    }
    if obj.contains_key("return_type_notation") {
        return "(..)".to_owned();
    }
    String::new()
}

fn render_generic_arg(ctx: &DocContext<'_>, a: &Value) -> String {
    if let Some(s) = a.as_str() {
        return if s == "infer" {
            "_".to_owned()
        } else {
            s.to_owned()
        };
    }
    let Some(obj) = a.as_object() else {
        return "_".to_owned();
    };
    if let Some(lt) = obj.get("lifetime").and_then(Value::as_str) {
        return lt.to_owned();
    }
    if let Some(ty) = obj.get("type") {
        return render_type(ctx, ty);
    }
    if let Some(c) = obj.get("const") {
        return c
            .get("expr")
            .or_else(|| c.get("value"))
            .and_then(Value::as_str)
            .unwrap_or("_")
            .to_owned();
    }
    "_".to_owned()
}

fn render_assoc_constraint(ctx: &DocContext<'_>, c: &Value) -> Option<String> {
    let name = c.get("name").and_then(Value::as_str)?;
    let args = c
        .get("args")
        .filter(|v| !matches!(v, Value::Null))
        .map(|a| render_generic_args(ctx, a))
        .unwrap_or_default();
    let binding = c.get("binding").and_then(Value::as_object)?;
    if let Some(eq) = binding.get("equality") {
        return Some(format!("{name}{args} = {}", render_term(ctx, eq)));
    }
    if let Some(cs) = binding.get("constraint").and_then(Value::as_array) {
        return Some(format!("{name}{args}: {}", render_bounds(ctx, cs)));
    }
    None
}

fn render_term(ctx: &DocContext<'_>, term: &Value) -> String {
    let Some(obj) = term.as_object() else {
        return "_".to_owned();
    };
    if let Some(ty) = obj.get("type") {
        return render_type(ctx, ty);
    }
    if let Some(c) = obj.get("constant") {
        return c
            .get("expr")
            .or_else(|| c.get("value"))
            .and_then(Value::as_str)
            .unwrap_or("_")
            .to_owned();
    }
    "_".to_owned()
}

fn render_type(ctx: &DocContext<'_>, ty: &Value) -> String {
    if let Some(s) = ty.as_str() {
        return if s == "infer" {
            "_".to_owned()
        } else {
            s.to_owned()
        };
    }
    let Some(obj) = ty.as_object() else {
        return "_".to_owned();
    };
    if let Some(rp) = obj.get("resolved_path") {
        return render_path(ctx, rp);
    }
    if let Some(g) = obj.get("generic").and_then(Value::as_str) {
        return g.to_owned();
    }
    if let Some(p) = obj.get("primitive").and_then(Value::as_str) {
        return p.to_owned();
    }
    if let Some(br) = obj.get("borrowed_ref") {
        let mut s = "&".to_owned();
        if let Some(lt) = br.get("lifetime").and_then(Value::as_str) {
            s.push_str(lt);
            s.push(' ');
        }
        if br
            .get("is_mutable")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            s.push_str("mut ");
        }
        if let Some(inner) = br.get("type") {
            s.push_str(&render_type(ctx, inner));
        }
        return s;
    }
    if let Some(rp) = obj.get("raw_pointer") {
        let mut_kw = if rp
            .get("is_mutable")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            "mut"
        } else {
            "const"
        };
        let inner = rp
            .get("type")
            .map(|t| render_type(ctx, t))
            .unwrap_or_else(|| "_".to_owned());
        return format!("*{mut_kw} {inner}");
    }
    if let Some(sl) = obj.get("slice") {
        return format!("[{}]", render_type(ctx, sl));
    }
    if let Some(arr) = obj.get("array") {
        let elem = arr
            .get("type")
            .map(|t| render_type(ctx, t))
            .unwrap_or_else(|| "_".to_owned());
        let len = arr.get("len").and_then(Value::as_str).unwrap_or("_");
        return format!("[{elem}; {len}]");
    }
    if let Some(tup) = obj.get("tuple").and_then(Value::as_array) {
        let elems: Vec<String> = tup.iter().map(|t| render_type(ctx, t)).collect();
        return match elems.as_slice() {
            [] => "()".to_owned(),
            [one] => format!("({one},)"),
            many => format!("({})", many.join(", ")),
        };
    }
    if let Some(it) = obj.get("impl_trait").and_then(Value::as_array) {
        return format!("impl {}", render_bounds(ctx, it));
    }
    if let Some(dt) = obj.get("dyn_trait") {
        let mut parts = Vec::new();
        if let Some(traits) = dt.get("traits").and_then(Value::as_array) {
            for pt in traits {
                let hrtb = render_hrtb(ctx, pt.get("generic_params"));
                if let Some(tr) = pt.get("trait") {
                    parts.push(format!("{hrtb}{}", render_path(ctx, tr)));
                }
            }
        }
        if let Some(lt) = dt.get("lifetime").and_then(Value::as_str) {
            parts.push(lt.to_owned());
        }
        return format!("dyn {}", parts.join(" + "));
    }
    if let Some(fp) = obj.get("function_pointer") {
        let mut s = render_hrtb(ctx, fp.get("generic_params"));
        if let Some(header) = fp.get("header") {
            render_header(header, &mut s);
        }
        s.push_str("fn(");
        if let Some(sig) = fp.get("sig") {
            let mut args = Vec::new();
            if let Some(inputs) = sig.get("inputs").and_then(Value::as_array) {
                for pair in inputs {
                    if let Some(arr) = pair.as_array()
                        && arr.len() == 2
                    {
                        args.push(render_type(ctx, &arr[1]));
                    }
                }
            }
            if sig
                .get("is_c_variadic")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                args.push("...".to_owned());
            }
            s.push_str(&args.join(", "));
            s.push(')');
            if let Some(ret) = sig.get("output")
                && !matches!(ret, Value::Null)
            {
                s.push_str(" -> ");
                s.push_str(&render_type(ctx, ret));
            }
        } else {
            s.push(')');
        }
        return s;
    }
    if let Some(qp) = obj.get("qualified_path") {
        let name = qp.get("name").and_then(Value::as_str).unwrap_or("_");
        let self_ty = qp
            .get("self_type")
            .map(|t| render_type(ctx, t))
            .unwrap_or_else(|| "_".to_owned());
        let args = qp
            .get("args")
            .filter(|v| !matches!(v, Value::Null))
            .map(|a| render_generic_args(ctx, a))
            .unwrap_or_default();
        return match qp.get("trait") {
            None | Some(Value::Null) => format!("{self_ty}::{name}{args}"),
            Some(tr) => {
                let tr_s = render_path(ctx, tr);
                if tr_s.is_empty() || tr_s == "_" {
                    format!("{self_ty}::{name}{args}")
                } else {
                    format!("<{self_ty} as {tr_s}>::{name}{args}")
                }
            }
        };
    }
    if let Some(pat) = obj.get("pat") {
        let base = pat
            .get("type")
            .map(|t| render_type(ctx, t))
            .unwrap_or_else(|| "_".to_owned());
        return base;
    }
    "_".to_owned()
}

// ------------------------------------------------------------------------------------------------ rustdoc invocation & CONTRACT.md check

/// Invoke the pinned toolchain's `cargo doc` to emit rustdoc JSON for `krate` under `root`.
pub fn generate_rustdoc_json(
    root: &Path,
    krate: &str,
    target_dir: &Path,
) -> Result<Vec<u8>, String> {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root)
        .args(["doc", "--no-deps", "--locked", "-p", krate, "--lib"])
        .env("RUSTDOCFLAGS", "-Z unstable-options --output-format json")
        .env("CARGO_TARGET_DIR", target_dir);

    let output = cmd
        .output()
        .map_err(|e| format!("api-listing: failed to run `cargo doc` for `{krate}`: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "api-listing: `cargo doc` for `{krate}` exited {}: {}",
            output.status,
            stderr.trim()
        ));
    }

    let snake = krate.replace('-', "_");
    let json_path = target_dir.join("doc").join(format!("{snake}.json"));
    fs::read(&json_path).map_err(|e| {
        format!(
            "api-listing: cannot read rustdoc JSON `{}`: {e}",
            json_path.display()
        )
    })
}

/// Parse the pinned `api-listing <krate> sha256:<64-hex>` digest from `## Public types and formats`
/// in `contract_md`, plus any optional embedded ```` ```api-listing ```` block in that section.
pub fn parse_contract_freeze(
    contract_md: &str,
    krate: &str,
) -> Result<(String, Option<Vec<u8>>), String> {
    let section = public_types_section(contract_md).ok_or_else(|| {
        format!("CONTRACT.md has no `## Public types and formats` section for `{krate}`")
    })?;

    let prefix = format!("api-listing {krate} sha256:");
    let mut found_digests = Vec::new();
    for line in section.lines() {
        let mut rest = line;
        while let Some(pos) = rest.find(&prefix) {
            let after = &rest[pos + prefix.len()..];
            let hex: String = after.chars().take_while(char::is_ascii_hexdigit).collect();
            found_digests.push(hex);
            rest = after;
        }
    }

    let digest = match found_digests.as_slice() {
        [] => {
            return Err(format!(
                "CONTRACT.md `## Public types and formats` missing `{prefix}<64-hex>`"
            ));
        }
        [one] => one.clone(),
        many => {
            return Err(format!(
                "CONTRACT.md `## Public types and formats` has {} `{prefix}` entries; expected 1",
                many.len()
            ));
        }
    };

    if digest.len() != 64 || !digest.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(format!(
            "CONTRACT.md `{prefix}{digest}` is not 64 lowercase hex digits"
        ));
    }

    let embedded = extract_embedded_listing_block(section)?;
    Ok((digest, embedded))
}

fn public_types_section(text: &str) -> Option<&str> {
    let hs = contracts::headings(text);
    let idx = hs
        .iter()
        .position(|h| h.text == "Public types and formats")?;
    let lines: Vec<&str> = text.lines().collect();
    let start_line = hs[idx].line as usize;
    let end_line = hs
        .get(idx + 1)
        .map_or(lines.len(), |next| next.line as usize - 1);
    let start_byte = line_offset(text, start_line);
    let end_byte = line_offset(text, end_line);
    Some(&text[start_byte..end_byte])
}

fn line_offset(text: &str, zero_based_line: usize) -> usize {
    if zero_based_line == 0 {
        return 0;
    }
    let mut count = 0usize;
    for (idx, b) in text.bytes().enumerate() {
        if b == b'\n' {
            count += 1;
            if count == zero_based_line {
                return idx + 1;
            }
        }
    }
    text.len()
}

fn extract_embedded_listing_block(section: &str) -> Result<Option<Vec<u8>>, String> {
    let mut blocks: Vec<String> = Vec::new();
    let mut in_block = false;
    let mut current = String::new();
    for line in section.lines() {
        if !in_block {
            let trimmed = line.trim();
            if trimmed == "```api-listing" {
                in_block = true;
                current.clear();
            }
        } else if line.trim() == "```" {
            in_block = false;
            blocks.push(std::mem::take(&mut current));
        } else {
            current.push_str(line);
            current.push('\n');
        }
    }
    if in_block {
        return Err("CONTRACT.md has an unclosed ```api-listing fenced block".to_owned());
    }
    match blocks.len() {
        0 => Ok(None),
        1 => Ok(Some(blocks.remove(0).into_bytes())),
        n => Err(format!(
            "CONTRACT.md has {n} ```api-listing fenced blocks under `## Public types and formats`; expected at most 1"
        )),
    }
}

/// Verify `listing_bytes` against `contract_md` for `krate`. Returns the verified SHA-256 hex.
pub fn check_against_contract(
    krate: &str,
    listing_bytes: &[u8],
    contract_md: &str,
) -> Result<String, String> {
    let (expected_digest, embedded) = parse_contract_freeze(contract_md, krate)?;
    let actual_digest = listing_digest(listing_bytes);
    if actual_digest != expected_digest {
        return Err(format!(
            "api-listing mismatch for `{krate}`: CONTRACT.md pins sha256:{expected_digest}, observed sha256:{actual_digest}"
        ));
    }
    if let Some(embedded_bytes) = embedded
        && embedded_bytes != listing_bytes
    {
        let emb_hex = listing_digest(&embedded_bytes);
        return Err(format!(
            "api-listing embedded block mismatch for `{krate}`: embedded sha256:{emb_hex}, observed sha256:{actual_digest}"
        ));
    }
    Ok(actual_digest)
}

// The authz contract pins the whole core API but embeds only its own public items.
// Compare real paths, including re-exports, without matching lookalike modules or types
// mentioned only inside a signature.
fn check_authz(core: &[u8], digest: &str, contract: &str) -> Result<(), String> {
    let (parent, block) = parse_contract_freeze(contract, "fforest-core")?;
    if parent != digest {
        return Err(format!(
            "parent sha256:{parent} differs from core sha256:{digest}"
        ));
    }
    let block = block.ok_or("missing authorization listing")?;
    let mut slice = Vec::new();
    for line in core.split_inclusive(|&b| b == b'\n') {
        if let Some(path) = line.split(|&b| b == b' ').nth(1)
            && (path == b"fforest_core::authz" || path.starts_with(b"fforest_core::authz::"))
        {
            slice.extend_from_slice(line);
        }
    }
    if slice.is_empty() || block != slice {
        return Err("embedded authorization listing differs from the live core API".to_owned());
    }
    check_against_contract("fforest-core::authz", &slice, contract).map(|_| ())
}

/// CLI entry point for `xtask api-listing`.
pub fn command(args: &[String]) -> u8 {
    let mut check_mode = false;
    let mut print_digest = false;
    let mut root = PathBuf::from(".");
    let mut json_file: Option<PathBuf> = None;
    let mut target_dir: Option<PathBuf> = None;
    let mut positional: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--check" => check_mode = true,
            "--digest" => print_digest = true,
            "--root" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("{USAGE}");
                    return 2;
                };
                root = PathBuf::from(val);
                i += 1;
            }
            "--json-file" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("{USAGE}");
                    return 2;
                };
                json_file = Some(PathBuf::from(val));
                i += 1;
            }
            "--target-dir" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("{USAGE}");
                    return 2;
                };
                target_dir = Some(PathBuf::from(val));
                i += 1;
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return 0;
            }
            other if other.starts_with('-') => {
                eprintln!("api-listing: unknown option `{other}`\n{USAGE}");
                return 2;
            }
            other => positional.push(other.to_owned()),
        }
        i += 1;
    }

    let resolved_target = target_dir.unwrap_or_else(|| root.join("target").join("api-listing"));

    if check_mode {
        if json_file.is_some() {
            eprintln!("api-listing: `--json-file` cannot be combined with `--check`");
            return 2;
        }
        let crates: Vec<String> = if positional.is_empty() {
            DEFAULT_CHECK_CRATES
                .iter()
                .map(|s| (*s).to_owned())
                .collect()
        } else {
            positional
        };
        let mut failed = false;
        for krate in &crates {
            let json = match generate_rustdoc_json(&root, krate, &resolved_target) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("{e}");
                    return EXIT_IO;
                }
            };
            let listing = match extract_listing(&json) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("{e}");
                    return EXIT_IO;
                }
            };
            let contract_path = root.join("crates").join(krate).join("CONTRACT.md");
            let contract_md = match fs::read_to_string(&contract_path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!(
                        "api-listing: cannot read `{}`: {e}",
                        contract_path.display()
                    );
                    return EXIT_IO;
                }
            };
            match check_against_contract(krate, &listing, &contract_md) {
                Ok(hex) => {
                    if krate == "fforest-core" {
                        let path = root.join("crates/fforest-core/src/authz/CONTRACT.md");
                        let authz = match fs::read_to_string(&path) {
                            Ok(s) => s,
                            Err(e) => {
                                eprintln!("api-listing: cannot read {}: {e}", path.display());
                                return EXIT_IO;
                            }
                        };
                        if let Err(e) = check_authz(&listing, &hex, &authz) {
                            eprintln!("api-listing: {}: {e}", path.display());
                            failed = true;
                            continue;
                        }
                    }
                    println!("api-listing {krate} sha256:{hex}");
                }
                Err(e) => {
                    eprintln!("{e}");
                    failed = true;
                }
            }
        }
        return if failed { EXIT_MISMATCH } else { 0 };
    }

    if positional.len() != 1 {
        eprintln!("{USAGE}");
        return 2;
    }
    let krate = &positional[0];
    let json = match json_file {
        Some(path) => match fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("api-listing: cannot read `{}`: {e}", path.display());
                return EXIT_IO;
            }
        },
        None => match generate_rustdoc_json(&root, krate, &resolved_target) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("{e}");
                return EXIT_IO;
            }
        },
    };
    let listing = match extract_listing(&json) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{e}");
            return EXIT_IO;
        }
    };
    if print_digest {
        println!("api-listing {krate} sha256:{}", listing_digest(&listing));
    } else {
        use std::io::Write as _;
        let mut stdout = std::io::stdout().lock();
        if let Err(e) = stdout.write_all(&listing) {
            eprintln!("api-listing: write stdout failed: {e}");
            return EXIT_IO;
        }
    }
    0
}

#[cfg(test)]
#[path = "api_listing/tests.rs"]
mod tests;
