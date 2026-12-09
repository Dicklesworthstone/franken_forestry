//! `xtask check-caps` (§30.8 INV-CX-1, BD-013; B3D-WP-00-33, -01a-49, -01a-55, -02b-26, -03-25, -04-25, -00-46,
//! -06a-114): capabilities by resolved path. Every `.rs` file of every Cargo target (lib, bins, tests, benches,
//! examples, build scripts) of every member of every configured workspace is scanned; `use` trees (`as` aliases,
//! globs, nested groups, `pub use` re-exports followed across the workspace), fully qualified paths, `crate::`/
//! `self::`/`super::` paths and bare names bound by a `use` resolve to canonical paths (`std::time::Instant::now`,
//! `asupersync::Cx`, `fforest-claim::cap::TransformCap::leaf`). Each occurrence carries its `#[cfg(test)]` scope and
//! whether the test item that holds it is private. The rules, each FFOREST-REF-516 CxOutsideRuntime (exit 8):
//!
//! - **runtime-only**: `asupersync::*` (FF-AS-00's `crates`), `open_child_region`, `std::thread::spawn`, any
//!   `std::thread::Builder` reference, `std::thread::scope`, `rand::*`, `rand_core::OsRng`, `getrandom::*`,
//!   `fastrand::*`: only in `fforest-runtime`;
//! - **entropy-provider**: std's `RandomState` (both paths) or a Cargo.lock package with a direct `getrandom`
//!   dependency, unless the package has its own stack row or is in FF-AS-00's lock closure: only in `fforest-runtime`;
//! - **clock**: `std::time::{SystemTime,Instant}::now`: `fforest-runtime`, `fforest-ingest::clock`, `xtask`,
//!   `fforest-verify::testpit`;
//! - **process**: `std::process::Command`: `fforest-runtime`, `fforest-ingest::{mirror,quarantine,compile}`,
//!   `fforest-fa-bridge`, `fforest-mcp`, `fforest-verify::testpit`, `xtask`;
//! - **s0k-io**: `std::{fs,net,env}` in a module of layer S0 or K0–K4, except environment reads and local fixture
//!   files inside a private `#[cfg(test)]` item (a call whose argument is built only from
//!   `env!("CARGO_MANIFEST_DIR")` and string literals, or is one relative literal with no `..` and no leading `/`);
//!   `std::net` is refused there too;
//! - **build-script**: a `build.rs` (custom-build target) in an S0/K crate;
//! - **capability-path**: `CalibrationEvidence::verified` (fforest-ledger, fforest-verify),
//!   `VerifiedHumanAct::verified` (fforest-ledger::humanact) and `TransformCap::leaf` (fforest-ingest,
//!   fforest-ledger, fforest-landbase::coverage) of `fforest-claim`;
//! - **confined:<row>**: a path into the `crates` of any stack row with a non-empty `confined_to`, outside those
//!   module paths (read from every row; text after the path, such as a parenthetical, is not part of it).
//!
//! No claims: procedural macros and `macro_rules!` expansions are not expanded (a `macro_rules!` body is scanned in
//! the module that defines it); `Self::` paths and method-call syntax are not resolved; a bare name brought in only
//! by a glob import is resolved when it is called or capitalised. Exit 5 on an unreadable input, 2 on usage.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::layers::{self, Layer, Package, Registry, TargetKind, Tok, Token};
use crate::stack::FoundationRow;
use crate::{allowlist, p8, pins, runtime_ids, toml};

pub const REFUSAL: &str = "FFOREST-REF-516 CxOutsideRuntime";
pub const EXIT_CODE: u8 = 8;
pub const RUNTIME_PKG: &str = "fforest-runtime";
pub const USAGE: &str = "usage: xtask check-caps [--root DIR] [--json]";
const MAX_HOPS: u8 = 8;

/// Clock paths and the modules that may read the wall clock.
pub const CLOCK: [&str; 2] = ["std::time::SystemTime::now", "std::time::Instant::now"];
pub const CLOCK_OK: [&str; 4] = [
    RUNTIME_PKG,
    "fforest-ingest::clock",
    "xtask",
    "fforest-verify::testpit",
];
pub const PROCESS: &str = "std::process::Command";
pub const PROCESS_OK: [&str; 8] = [
    RUNTIME_PKG,
    "fforest-ingest::mirror",
    "fforest-ingest::quarantine",
    "fforest-ingest::compile",
    "fforest-fa-bridge",
    "fforest-mcp",
    "fforest-verify::testpit",
    "xtask",
];
/// Runtime-only std paths (B3D-WP-00-33 (4): any `Builder` reference and `scope`).
pub const THREAD: [&str; 3] = [
    "std::thread::spawn",
    "std::thread::Builder",
    "std::thread::scope",
];
/// Runtime-only crates and paths besides FF-AS-00's crates.
pub const RNG: [&str; 4] = ["rand", "rand_core::OsRng", "getrandom", "fastrand"];
pub const RANDOM_STATE: [&str; 2] = [
    "std::collections::hash_map::RandomState",
    "std::hash::RandomState",
];
pub const S0K_IO: [&str; 3] = ["std::fs", "std::net", "std::env"];
/// `fforest-claim` capability paths: (type, function, the modules that may call it).
pub const CAPABILITY: [(&str, &str, &[&str]); 3] = [
    (
        "CalibrationEvidence",
        "verified",
        &["fforest-ledger", "fforest-verify"],
    ),
    (
        "VerifiedHumanAct",
        "verified",
        &["fforest-ledger::humanact"],
    ),
    (
        "TransformCap",
        "leaf",
        &[
            "fforest-ingest",
            "fforest-ledger",
            "fforest-landbase::coverage",
        ],
    ),
];
pub const CLAIM_PKG: &str = "fforest-claim";
/// `BD-150` / `B3D-WP-05a-05`: `fit_no_io` rule scoped to `fforest-growth::fit` and its fit integration tests.
pub const FIT_MODULE: &str = "fforest-growth::fit";
pub const FIT_NO_IO: [&str; 5] = [
    "std::fs",
    "std::net",
    "std::env",
    "std::io",
    "std::process",
];
pub const FIT_NO_PATH: [&str; 2] = ["std::path::Path", "std::path::PathBuf"];

fn is_fit_scope(module: &str, is_integration_test: bool) -> bool {
    layers::within(module, FIT_MODULE)
        || (is_integration_test
            && module.strip_prefix("fforest-growth::").is_some_and(|rest| {
                let target = rest.split("::").next().unwrap_or("");
                target == "fit" || target.starts_with("fit_")
            }))
}

/// Where an occurrence sits relative to `#[cfg(test)]` (and `#[test]`): outside test code, inside a private test
/// item, or inside a test item some enclosing item of which is `pub`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TestScope {
    Prod,
    PrivateTest,
    PublicTest,
}

impl TestScope {
    fn enter(self, test: bool, public: bool) -> TestScope {
        match self {
            TestScope::Prod if test && public => TestScope::PublicTest,
            TestScope::Prod if test => TestScope::PrivateTest,
            TestScope::PrivateTest if public => TestScope::PublicTest,
            s => s,
        }
    }
}

/// One path occurrence as written.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Occ {
    segs: Vec<String>,
    line: usize,
    scope: TestScope,
    /// A `use` (or `extern crate`) declaration rather than an expression or type path.
    is_use: bool,
    /// A bare name (one segment, not a `use`).
    bare: bool,
    /// The argument tokens when the path is called.
    call: Option<Vec<Tok>>,
    /// True when the occurrence sits in a `pub` item signature, `pub` field, `pub enum` variant,
    /// or `pub use` declaration (`fit_no_io`, `B3D-WP-05a-05`).
    in_pub_sig: bool,
}

#[derive(Debug, Clone, Default)]
struct Module {
    path: String,
    file: String,
    children: BTreeSet<String>,
    /// Names of items defined here (fn, struct, enum, trait, type, const, static, union).
    items: BTreeSet<String>,
    uses: Vec<layers::Use>,
    occs: Vec<Occ>,
}

struct Decl {
    module: String,
    inline: Vec<String>,
    path_attr: Option<String>,
    scope: TestScope,
}

const ITEM_KW: [&str; 8] = [
    "fn", "struct", "enum", "trait", "type", "const", "static", "union",
];
const KEYWORDS: [&str; 38] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];

fn tk(toks: &[Token], i: usize) -> Option<&Tok> {
    layers::tok(toks, i)
}

/// The index of the bracket closing the one opening at `i`.
fn closing(toks: &[Token], i: usize, open: char, close: char) -> usize {
    let mut depth = 0usize;
    let mut j = i;
    while j < toks.len() {
        match &toks[j].tok {
            Tok::Punct(c) if *c == open => depth += 1,
            Tok::Punct(c) if *c == close => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return j;
                }
            }
            _ => {}
        }
        j += 1;
    }
    toks.len().saturating_sub(1)
}

/// `cfg(test)`, `cfg(all(test, …))` and the like (never under `not`).
fn is_cfg_test(inner: &[Token]) -> bool {
    layers::is_ident(tk(inner, 0), "cfg")
        && inner.iter().any(|t| t.tok == Tok::Ident("test".into()))
        && !inner.iter().any(|t| t.tok == Tok::Ident("not".into()))
}

struct Frame {
    module: usize,
    depth: usize,
    inline: Vec<String>,
    scope: TestScope,
    pub_enum: bool,
}

/// Parse one file of module `path`, whose root sits in `root_scope`.
fn parse_file(
    file: &str,
    path: &str,
    src: &str,
    root_scope: TestScope,
) -> (Vec<Module>, Vec<Decl>) {
    let toks = layers::lex(src);
    let mut mods = vec![Module {
        path: path.to_owned(),
        file: file.to_owned(),
        ..Module::default()
    }];
    let mut frames = vec![Frame {
        module: 0,
        depth: 0,
        inline: Vec::new(),
        scope: root_scope,
        pub_enum: false,
    }];
    let mut decls = Vec::new();
    let mut depth = 0usize;
    let mut paren_depth = 0usize;
    let (mut p_test, mut p_pub, mut p_pub_sig, mut p_is_enum, mut p_path) =
        (false, false, false, false, None::<String>);
    let mut i = 0;
    while i < toks.len() {
        let (cur, cur_scope, inline, cur_pub_enum) =
            frames.last().map_or((0, root_scope, Vec::new(), false), |f| {
                (f.module, f.scope, f.inline.clone(), f.pub_enum)
            });
        let prev = i.checked_sub(1).and_then(|p| tk(&toks, p));
        match &toks[i].tok {
            Tok::Punct('#') => {
                let inner_attr = tk(&toks, i + 1) == Some(&Tok::Punct('!'));
                let open = if inner_attr { i + 2 } else { i + 1 };
                if tk(&toks, open) != Some(&Tok::Punct('[')) {
                    i += 1;
                    continue;
                }
                let end = closing(&toks, open, '[', ']');
                let inner = &toks[open + 1..end];
                let test = is_cfg_test(inner)
                    || (inner.len() == 1 && layers::is_ident(tk(inner, 0), "test"));
                if inner_attr {
                    if test && let Some(f) = frames.last_mut() {
                        f.scope = f.scope.enter(true, false);
                    }
                } else if test {
                    p_test = true;
                }
                if layers::is_ident(tk(inner, 0), "path")
                    && tk(inner, 1) == Some(&Tok::Punct('='))
                    && let Some(Tok::Str(s)) = tk(inner, 2)
                {
                    p_path = Some(s.clone());
                }
                i = end + 1;
            }
            Tok::Ident(k) if k == "pub" => {
                p_pub = true;
                i += 1;
                if tk(&toks, i) == Some(&Tok::Punct('(')) {
                    i = closing(&toks, i, '(', ')') + 1;
                }
            }
            Tok::Ident(k) if k == "mod" && matches!(tk(&toks, i + 1), Some(Tok::Ident(_))) => {
                let Some(Tok::Ident(name)) = tk(&toks, i + 1) else {
                    unreachable!()
                };
                let name = name.clone();
                let child = format!("{}::{name}", mods[cur].path);
                mods[cur].children.insert(name.clone());
                let scope = cur_scope.enter(p_test, p_pub);
                match tk(&toks, i + 2) {
                    Some(Tok::Punct(';')) => {
                        decls.push(Decl {
                            module: child,
                            inline: inline.clone(),
                            path_attr: p_path.take(),
                            scope,
                        });
                        i += 3;
                    }
                    Some(Tok::Punct('{')) => {
                        depth += 1;
                        let mut names = inline.clone();
                        names.push(name);
                        mods.push(Module {
                            path: child,
                            file: file.to_owned(),
                            ..Module::default()
                        });
                        frames.push(Frame {
                            module: mods.len() - 1,
                            depth,
                            inline: names,
                            scope,
                            pub_enum: false,
                        });
                        i += 3;
                    }
                    _ => i += 2,
                }
                (p_test, p_pub, p_pub_sig, p_is_enum, p_path) = (false, false, false, false, None);
            }
            // `use<'a>` is a capture bound, not a use declaration.
            Tok::Ident(k) if k == "use" && tk(&toks, i + 1) != Some(&Tok::Punct('<')) => {
                let scope = cur_scope.enter(p_test, p_pub);
                let public = layers::is_public(&toks, i);
                let mut j = i + 1;
                let mut items = Vec::new();
                layers::use_tree(&toks, &mut j, &[], public, &mut items);
                for u in &items {
                    mods[cur].occs.push(Occ {
                        segs: u.segs.clone(),
                        line: u.line,
                        scope,
                        is_use: true,
                        bare: false,
                        call: None,
                        in_pub_sig: public,
                    });
                }
                mods[cur].uses.extend(items);
                while j < toks.len() && toks[j].tok != Tok::Punct(';') {
                    j += 1;
                }
                i = j + 1;
                (p_test, p_pub, p_pub_sig, p_is_enum, p_path) = (false, false, false, false, None);
            }
            Tok::Ident(k) if k == "extern" && layers::is_ident(tk(&toks, i + 1), "crate") => {
                if let Some(Tok::Ident(name)) = tk(&toks, i + 2) {
                    let (bind, renamed) = match (tk(&toks, i + 3), tk(&toks, i + 4)) {
                        (Some(Tok::Ident(a)), Some(Tok::Ident(b))) if a == "as" => {
                            (b.clone(), true)
                        }
                        _ => (name.clone(), false),
                    };
                    let segs = vec!["::".to_owned(), name.clone()];
                    let public = layers::is_public(&toks, i);
                    mods[cur].occs.push(Occ {
                        segs: segs.clone(),
                        line: toks[i].line,
                        scope: cur_scope.enter(p_test, p_pub),
                        is_use: true,
                        bare: false,
                        call: None,
                        in_pub_sig: public,
                    });
                    mods[cur].uses.push(layers::Use {
                        segs,
                        bind: Some(bind),
                        renamed,
                        public,
                        glob: false,
                        line: toks[i].line,
                    });
                }
                i += 3;
            }
            Tok::Ident(k)
                if ITEM_KW.contains(&k.as_str())
                    && matches!(tk(&toks, i + 1), Some(Tok::Ident(_))) =>
            {
                if let Some(Tok::Ident(name)) = tk(&toks, i + 1)
                    && !KEYWORDS.contains(&name.as_str())
                {
                    if p_pub {
                        p_pub_sig = true;
                        p_is_enum = k == "enum";
                    }
                    mods[cur].items.insert(name.clone());
                    i += 2;
                } else {
                    i += 1;
                }
            }
            Tok::Punct('(') => {
                paren_depth += 1;
                i += 1;
            }
            Tok::Punct(')') => {
                paren_depth = paren_depth.saturating_sub(1);
                i += 1;
            }
            Tok::Punct('{') => {
                depth += 1;
                frames.push(Frame {
                    module: cur,
                    depth,
                    inline,
                    scope: cur_scope.enter(p_test, p_pub),
                    pub_enum: p_pub_sig && p_is_enum,
                });
                (p_test, p_pub, p_pub_sig, p_is_enum) = (false, false, false, false);
                i += 1;
            }
            Tok::Punct('}') => {
                if frames.len() > 1 && frames.last().is_some_and(|f| f.depth == depth) {
                    frames.pop();
                }
                depth = depth.saturating_sub(1);
                (p_test, p_pub, p_pub_sig, p_is_enum, p_path) = (false, false, false, false, None);
                i += 1;
            }
            Tok::Punct(';') => {
                (p_test, p_pub, p_pub_sig, p_is_enum, p_path) = (false, false, false, false, None);
                i += 1;
            }
            Tok::Punct(',') => {
                if paren_depth == 0 {
                    p_pub = false;
                }
                i += 1;
            }
            Tok::Ident(x) => {
                let next = tk(&toks, i + 1);
                let multi = next == Some(&Tok::Sep)
                    && matches!(tk(&toks, i + 2), Some(Tok::Ident(_)))
                    && x != "Self"
                    && prev != Some(&Tok::Sep)
                    && prev != Some(&Tok::Punct('.'))
                    && !layers::is_ident(prev, "in")
                    && (prev != Some(&Tok::Punct('$')) || x == "crate");
                if multi {
                    let (segs, j) = layers::path_at(&toks, i);
                    let call = call_args(&toks, j);
                    mods[cur].occs.push(Occ {
                        segs,
                        line: toks[i].line,
                        scope: cur_scope,
                        is_use: false,
                        bare: false,
                        call,
                        in_pub_sig: p_pub || p_pub_sig || cur_pub_enum,
                    });
                    i = j;
                    continue;
                }
                let bare = next != Some(&Tok::Sep)
                    && next != Some(&Tok::Punct('!'))
                    && !matches!(prev, Some(Tok::Sep | Tok::Punct('.' | '$')))
                    && !KEYWORDS.contains(&x.as_str())
                    && !matches!(prev, Some(Tok::Ident(p)) if matches!(p.as_str(), "let" | "mut" | "fn" | "mod"));
                if bare {
                    mods[cur].occs.push(Occ {
                        segs: vec![x.clone()],
                        line: toks[i].line,
                        scope: cur_scope,
                        is_use: false,
                        bare: true,
                        call: call_args(&toks, i + 1),
                        in_pub_sig: p_pub || p_pub_sig || cur_pub_enum,
                    });
                }
                i += 1;
            }
            Tok::Sep => {
                let leading = !matches!(prev, Some(Tok::Ident(_) | Tok::Punct('>' | ')' | ']')))
                    && matches!(tk(&toks, i + 1), Some(Tok::Ident(_)));
                if leading {
                    let (segs, j) = layers::path_at(&toks, i);
                    let call = call_args(&toks, j);
                    mods[cur].occs.push(Occ {
                        segs,
                        line: toks[i].line,
                        scope: cur_scope,
                        is_use: false,
                        bare: false,
                        call,
                        in_pub_sig: p_pub || p_pub_sig || cur_pub_enum,
                    });
                    i = j;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    (mods, decls)
}

/// The argument tokens of a call whose `(` is at `j`.
fn call_args(toks: &[Token], j: usize) -> Option<Vec<Tok>> {
    if tk(toks, j) != Some(&Tok::Punct('(')) {
        return None;
    }
    let end = closing(toks, j, '(', ')');
    Some(toks[j + 1..end].iter().map(|t| t.tok.clone()).collect())
}

/// The modules of one target, following `mod` declarations from its root file.
fn scan_target(
    base: &str,
    root_file: &str,
    root_scope: TestScope,
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<Module> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut queue = vec![(root_file.to_owned(), base.to_owned(), true, root_scope)];
    while let Some((file, path, mod_root, scope)) = queue.pop() {
        if !seen.insert(file.clone()) {
            continue;
        }
        let Some(src) = read(&file) else { continue };
        let (mods, decls) = parse_file(&file, &path, &src, scope);
        out.extend(mods);
        let own_dir = if mod_root {
            layers::dir_of(&file).to_owned()
        } else {
            layers::join(
                layers::dir_of(&file),
                file.rsplit('/')
                    .next()
                    .unwrap_or("")
                    .trim_end_matches(".rs"),
            )
        };
        for d in decls {
            let name = d.module.rsplit("::").next().unwrap_or("").to_owned();
            let candidates = match &d.path_attr {
                Some(p) => vec![layers::normalize(&layers::join(layers::dir_of(&file), p))],
                None => {
                    let dir = d
                        .inline
                        .iter()
                        .fold(own_dir.clone(), |acc, s| layers::join(&acc, s));
                    vec![
                        layers::join(&dir, &format!("{name}.rs")),
                        layers::join(&layers::join(&dir, &name), "mod.rs"),
                    ]
                }
            };
            if let Some(f) = candidates.into_iter().find(|f| read(f).is_some()) {
                let root = f.ends_with("/mod.rs") || f == "mod.rs";
                queue.push((f, d.module, root, d.scope));
            }
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------ resolution

const STD_CRATES: [&str; 5] = ["std", "core", "alloc", "proc_macro", "test"];

struct Scanned<'a> {
    pkg: &'a Package,
    base: String,
    is_integration_test: bool,
    externs: BTreeMap<String, String>,
    modules: Vec<Module>,
}

fn join_path(base: &str, rest: &[String]) -> String {
    let mut s = base.to_owned();
    for r in rest {
        s.push_str("::");
        s.push_str(r);
    }
    s
}

struct World<'a> {
    targets: Vec<Scanned<'a>>,
    local_crates: BTreeSet<String>,
    /// Module path → (target, module index).
    index: BTreeMap<String, (usize, usize)>,
    /// Per (target, module): first named non-glob `use` binding name → index in `m.uses`.
    named_uses: Vec<Vec<BTreeMap<String, usize>>>,
    /// Per (target, module): resolved glob target module paths (precomputed once per pass).
    globs: Vec<Vec<Vec<String>>>,
    /// `module::name` of every named `use` → its resolved target.
    bindings: BTreeMap<String, String>,
    /// Memoized `resolve_ident(ti, mi, name, 0, None)` during the occurrence pass.
    ident_cache: RefCell<BTreeMap<(usize, usize, String), Option<String>>>,
}

impl World<'_> {
    fn module(&self, path: &str) -> Option<&Module> {
        self.index
            .get(path)
            .map(|(t, m)| &self.targets[*t].modules[*m])
    }

    fn defines(&self, module: &str, name: &str) -> bool {
        let key = format!("{module}::{name}");
        self.bindings.contains_key(&key)
            || self
                .module(module)
                .is_some_and(|m| m.children.contains(name) || m.items.contains(name))
    }

    fn external(&self, path: &str) -> bool {
        let krate = path.split("::").next().unwrap_or("");
        !self.local_crates.contains(krate)
    }

    fn precompute_globs(&mut self) {
        self.globs.clear();
        let mut all = Vec::with_capacity(self.targets.len());
        for ti in 0..self.targets.len() {
            let mlen = self.targets[ti].modules.len();
            let mut t_globs = Vec::with_capacity(mlen);
            for mi in 0..mlen {
                let mut mg = Vec::new();
                for u in &self.targets[ti].modules[mi].uses {
                    if u.glob
                        && let Some(g) = self.resolve(ti, mi, &u.segs, 1, None, false)
                    {
                        mg.push(g);
                    }
                }
                t_globs.push(mg);
            }
            all.push(t_globs);
        }
        self.globs = all;
    }

    /// Resolve a single non-keyword identifier `name` in `(ti, mi)`.
    fn resolve_ident(
        &self,
        ti: usize,
        mi: usize,
        name: &str,
        depth: u8,
        skip: Option<&str>,
        use_cache: bool,
    ) -> Option<String> {
        if depth > MAX_HOPS {
            return None;
        }
        if use_cache && depth == 0 && skip.is_none() {
            let key = (ti, mi, name.to_owned());
            if let Some(hit) = self.ident_cache.borrow().get(&key) {
                return hit.clone();
            }
            let computed = self.resolve_ident_uncached(ti, mi, name, 0, None, true);
            self.ident_cache
                .borrow_mut()
                .insert(key, computed.clone());
            return computed;
        }
        self.resolve_ident_uncached(ti, mi, name, depth, skip, use_cache)
    }

    fn resolve_ident_uncached(
        &self,
        ti: usize,
        mi: usize,
        name: &str,
        depth: u8,
        skip: Option<&str>,
        use_cache: bool,
    ) -> Option<String> {
        let t = &self.targets[ti];
        let m = &t.modules[mi];
        if skip != Some(name)
            && let Some(&ui) = self.named_uses[ti][mi].get(name)
        {
            return self.resolve(ti, mi, &m.uses[ui].segs, depth + 1, Some(name), use_cache);
        }
        if m.children.contains(name) || m.items.contains(name) {
            return Some(format!("{}::{name}", m.path));
        }
        if let Some(p) = t.externs.get(name) {
            return Some(p.clone());
        }
        let globs_storage: Vec<String>;
        let globs: &[String] = if !self.globs.is_empty() {
            &self.globs[ti][mi]
        } else {
            globs_storage = m
                .uses
                .iter()
                .filter(|u| u.glob)
                .filter_map(|u| self.resolve(ti, mi, &u.segs, depth + 1, None, false))
                .collect();
            &globs_storage
        };
        if let Some(g) = globs
            .iter()
            .find(|g| !self.external(g) && self.defines(g, name))
        {
            return Some(format!("{g}::{name}"));
        }
        // A name a local glob target itself brings in through its own globs.
        for g in globs.iter().filter(|g| !self.external(g)) {
            if let Some(&(gti, gmi)) = self.index.get(g.as_str())
                && let Some(p) =
                    self.resolve_ident(gti, gmi, name, depth + 1, None, use_cache)
            {
                return Some(p);
            }
        }
        globs
            .iter()
            .find(|g| self.external(g))
            .map(|g| format!("{g}::{name}"))
    }

    /// Resolve `segs` written in module `(ti, mi)`.
    fn resolve(
        &self,
        ti: usize,
        mi: usize,
        segs: &[String],
        depth: u8,
        skip: Option<&str>,
        use_cache: bool,
    ) -> Option<String> {
        if depth > MAX_HOPS {
            return None;
        }
        let t = &self.targets[ti];
        let m = &t.modules[mi];
        let (head, rest) = segs.split_first()?;
        match head.as_str() {
            "::" => {
                let (name, rest) = rest.split_first()?;
                t.externs.get(name).map(|p| join_path(p, rest))
            }
            "crate" | "$crate" => Some(join_path(&t.base, rest)),
            "self" => Some(join_path(&m.path, rest)),
            "Self" => None,
            "super" => {
                let mut path = m.path.clone();
                let mut rest = segs;
                while rest.first().is_some_and(|s| s == "super") {
                    if path == t.base {
                        return None;
                    }
                    path = path.rsplit_once("::")?.0.to_owned();
                    rest = &rest[1..];
                }
                Some(join_path(&path, rest))
            }
            name => self
                .resolve_ident(ti, mi, name, depth, skip, use_cache)
                .map(|p| join_path(&p, rest)),
        }
    }

    /// Follow named bindings by longest prefix, up to [`MAX_HOPS`] times.
    fn rewrite(&self, path: &str) -> String {
        let mut p = path.to_owned();
        for _ in 0..MAX_HOPS {
            let Some((k, v)) = layers::longest_within(&self.bindings, &p) else {
                break;
            };
            let next = format!("{v}{}", &p[k.len()..]);
            if next == p {
                break;
            }
            p = next;
        }
        p
    }
}

// ------------------------------------------------------------------------------------------------ rules

/// One 516 finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    /// The canonical path.
    pub path: String,
    /// The path as written (alias form).
    pub written: String,
    pub module: String,
    pub layer: String,
    pub rules: Vec<String>,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{REFUSAL}: {}:{}: `{}` (written `{}`) in {} ({}): {}",
            self.file,
            self.line,
            self.path,
            self.written,
            self.module,
            self.layer,
            self.rules.join("; ")
        )
    }
}

fn within_any(module: &str, prefixes: &[&str]) -> bool {
    prefixes.iter().any(|p| layers::within(module, p))
}

fn is_s0k(layer: Option<Layer>) -> bool {
    matches!(
        layer,
        Some(Layer::S0 | Layer::K0 | Layer::K1 | Layer::K2 | Layer::K3 | Layer::K4)
    )
}

/// B3D-WP-00-33 (1): an argument built only from `env!("CARGO_MANIFEST_DIR")` and string literals, or one relative
/// string literal with no `..` and no leading `/`.
pub(crate) fn local_fixture_arg(arg: &[Tok]) -> bool {
    let arg: Vec<&Tok> = arg.iter().filter(|t| **t != Tok::Punct('&')).collect();
    if let [Tok::Str(s)] = arg.as_slice() {
        return !s.starts_with('/') && !s.split(['/', '\\']).any(|c| c == "..");
    }
    let mut manifest = false;
    let mut i = 0;
    while i < arg.len() {
        match arg[i] {
            Tok::Ident(e) if e == "env" => {
                let ok = arg.get(i + 1) == Some(&&Tok::Punct('!'))
                    && arg.get(i + 2) == Some(&&Tok::Punct('('))
                    && arg.get(i + 3) == Some(&&Tok::Str("CARGO_MANIFEST_DIR".into()))
                    && arg.get(i + 4) == Some(&&Tok::Punct(')'));
                if !ok {
                    return false;
                }
                manifest = true;
                i += 5;
                continue;
            }
            Tok::Ident(w)
                if matches!(
                    w.as_str(),
                    "concat" | "Path" | "PathBuf" | "std" | "path" | "new" | "from" | "join"
                ) => {}
            Tok::Str(_) | Tok::Sep | Tok::Punct('!' | '(' | ')' | ',' | '.') => {}
            _ => return false,
        }
        i += 1;
    }
    manifest
}

/// The inputs a check evaluates.
pub struct Inputs<'a> {
    pub registry: &'a Registry,
    pub packages: &'a [Package],
    pub rows: &'a [FoundationRow],
    /// Workspace root (`` for main, `ingest`, …) → Cargo.lock package → its direct dependency names.
    pub locks: &'a BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
}

/// The result of a check.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub packages: usize,
    pub files: usize,
    pub occurrences: usize,
    pub findings: Vec<Finding>,
}

/// Entropy providers of one workspace lock (B3D-WP-00-33 (2)): `getrandom` and every package with a direct
/// `getrandom` dependency, less packages with their own stack row and FF-AS-00's lock closure.
pub fn providers(
    lock: &BTreeMap<String, BTreeSet<String>>,
    rows: &[FoundationRow],
) -> BTreeSet<String> {
    let as_crates: Vec<&str> = rows
        .iter()
        .filter(|r| r.id == "FF-AS-00")
        .flat_map(|r| r.crates.iter().map(String::as_str))
        .collect();
    let mut closure: BTreeSet<&str> = lock
        .keys()
        .map(String::as_str)
        .filter(|n| *n == "asupersync" || as_crates.iter().any(|c| pins::crate_matches(c, n)))
        .collect();
    let mut frontier: Vec<&str> = closure.iter().copied().collect();
    while let Some(p) = frontier.pop() {
        for d in lock.get(p).into_iter().flatten() {
            if closure.insert(d.as_str()) {
                frontier.push(d.as_str());
            }
        }
    }
    let rowed = |n: &str| {
        rows.iter()
            .any(|r| r.crates.iter().any(|c| pins::crate_matches(c, n)))
    };
    lock.iter()
        .filter(|(n, deps)| *n == "getrandom" || deps.contains("getrandom"))
        .map(|(n, _)| n.clone())
        .filter(|n| !closure.contains(n.as_str()) && !rowed(n))
        .collect()
}

/// The workspace root (`` for main, `ingest`, …) a package's manifest sits under.
fn workspace_of(manifest: &str) -> String {
    allowlist::ClosureId::ALL
        .iter()
        .filter_map(|c| c.root())
        .filter(|r| !r.is_empty() && manifest.starts_with(&format!("{r}/")))
        .max_by_key(|r| r.len())
        .unwrap_or("")
        .to_owned()
}

/// Path text before any space or `(` (FF-NX-00's parentheticals are runtime gates, not paths).
fn confined_path(entry: &str) -> &str {
    entry.split([' ', '(']).next().unwrap_or("").trim()
}

/// The rule names `canonical` violates when named from `module` (layer `layer`) by occurrence `o`.
#[allow(clippy::too_many_arguments)]
fn rules_for(
    canonical: &str,
    module: &str,
    is_integration_test: bool,
    layer: Option<Layer>,
    o: &Occ,
    inputs: &Inputs<'_>,
    prov: &BTreeSet<String>,
    as_crates: &[&str],
) -> Vec<String> {
    let mut out = Vec::new();
    let krate = canonical.split("::").next().unwrap_or("");
    let last_seg = canonical.rsplit("::").next();
    let runtime = layers::within(module, RUNTIME_PKG);
    if !runtime {
        if as_crates.iter().any(|c| pins::crate_matches(c, krate)) {
            out.push("runtime-only: asupersync paths belong to fforest-runtime (take KernelCtl; submit a ReplicatePlan)".to_owned());
        } else if last_seg == Some("open_child_region") {
            out.push("runtime-only: open_child_region belongs to fforest-runtime".to_owned());
        } else if THREAD.iter().any(|p| layers::within(canonical, p)) {
            out.push("runtime-only: threads are spawned by fforest-runtime (spawn from an FF-ORA runner)".to_owned());
        } else if RNG.iter().any(|p| layers::within(canonical, p)) {
            out.push("runtime-only: entropy belongs to fforest-runtime (K uses Philox)".to_owned());
        }
        if RANDOM_STATE.iter().any(|p| layers::within(canonical, p)) || prov.contains(krate) {
            out.push("entropy-provider: needs §30.6 admission or fforest-runtime".to_owned());
        }
    }
    if CLOCK.contains(&canonical) && !within_any(module, &CLOCK_OK) {
        out.push(
            "clock: wall-clock reads belong to fforest-runtime, fforest-ingest::clock and T"
                .to_owned(),
        );
    }
    if layers::within(canonical, PROCESS) && !within_any(module, &PROCESS_OK) {
        out.push("process: std::process::Command outside its exempt modules".to_owned());
    }
    if is_s0k(layer)
        && let Some(root) = S0K_IO.iter().find(|p| layers::within(canonical, p))
    {
        let private = o.scope == TestScope::PrivateTest;
        let allowed = match *root {
            "std::env" => private,
            "std::fs" if private => {
                o.is_use
                    || match &o.call {
                        Some(arg) => local_fixture_arg(arg),
                        None => last_seg
                            .is_some_and(|s| s.starts_with(char::is_uppercase)),
                    }
            }
            _ => false,
        };
        if !allowed {
            let why = match (*root, o.scope) {
                ("std::net", _) => "network in S0/K, test code included",
                ("std::env", _) => {
                    "environment reads in S0/K only inside private #[cfg(test)] items"
                }
                (_, TestScope::PrivateTest) => {
                    "not a local fixture file (CARGO_MANIFEST_DIR or a relative literal)"
                }
                (_, TestScope::PublicTest) => "file I/O in a pub #[cfg(test)] item",
                _ => "file I/O in S0/K production code (take bytes, not paths)",
            };
            out.push(format!("s0k-io: {why}"));
        }
    }
    if is_fit_scope(module, is_integration_test) {
        if let Some(root) = FIT_NO_IO.iter().find(|p| layers::within(canonical, p)) {
            let private_fixture_fs = !is_integration_test
                && o.scope == TestScope::PrivateTest
                && *root == "std::fs"
                && (o.is_use
                    || match &o.call {
                        Some(arg) => local_fixture_arg(arg),
                        None => last_seg.is_some_and(|s| s.starts_with(char::is_uppercase)),
                    });
            if !private_fixture_fs {
                out.push(format!(
                    "fit_no_io: `{root}` forbidden in fforest-growth::fit (take compiled corpus bytes; B3D-WP-05a-05)"
                ));
            }
        }
        if FIT_NO_PATH.iter().any(|p| layers::within(canonical, p))
            && o.in_pub_sig
            && (is_integration_test || o.scope != TestScope::PrivateTest)
        {
            out.push(
                "fit_no_io: std::path::{Path,PathBuf} forbidden in public fit signatures (B3D-WP-05a-05)"
                    .to_owned(),
            );
        }
        if krate == "fforest-ingest" || krate == "fforest_ingest" {
            out.push(
                "fit_no_io: fforest-ingest import forbidden in fforest-growth::fit (B3D-WP-05a-05)"
                    .to_owned(),
            );
        }
    }
    if krate == CLAIM_PKG {
        let mut rev = canonical.rsplit("::");
        if let (Some(func), Some(ty)) = (rev.next(), rev.next()) {
            for (t, fun, ok) in CAPABILITY {
                if ty == t && func == fun && !within_any(module, ok) {
                    out.push(format!(
                        "capability-path: {t}::{fun} only in {}",
                        ok.join(", ")
                    ));
                }
            }
        }
    }
    for r in inputs.rows.iter().filter(|r| !r.confined_to.is_empty()) {
        if r.crates.iter().any(|c| pins::crate_matches(c, krate)) {
            let homes: Vec<&str> = r
                .confined_to
                .iter()
                .map(|e| confined_path(e))
                .filter(|p| !p.is_empty())
                .collect();
            if !within_any(module, &homes) {
                out.push(format!(
                    "confined:{}: outside its confined_to [{}]",
                    r.id,
                    homes.join(", ")
                ));
            }
        }
    }
    out
}

/// The rules over decoded inputs; `read` returns a repository-relative file's text.
pub fn evaluate(inputs: &Inputs<'_>, read: &dyn Fn(&str) -> Option<String>) -> Outcome {
    let lib_names: BTreeMap<&str, String> = inputs
        .packages
        .iter()
        .filter_map(|p| {
            p.targets
                .iter()
                .find(|t| t.kind == TargetKind::Lib)
                .map(|l| (p.name.as_str(), l.name.clone()))
        })
        .collect();
    let mut world = World {
        targets: Vec::new(),
        local_crates: BTreeSet::new(),
        index: BTreeMap::new(),
        named_uses: Vec::new(),
        globs: Vec::new(),
        bindings: BTreeMap::new(),
        ident_cache: RefCell::new(BTreeMap::new()),
    };
    let mut findings = BTreeSet::new();
    for p in inputs.packages {
        let crate_layer = inputs.registry.row(&p.name).map(|r| r.layer);
        for t in &p.targets {
            if t.kind == TargetKind::CustomBuild && is_s0k(crate_layer) {
                findings.insert(Finding {
                    file: t.src.clone(),
                    line: 1,
                    path: format!("{}::{}", p.name, t.name),
                    written: t.src.clone(),
                    module: p.name.clone(),
                    layer: crate_layer.map_or("none".to_owned(), |l| l.to_string()),
                    rules: vec!["build-script: an S0/K crate has no build script".to_owned()],
                });
            }
            let base = if t.kind == TargetKind::Lib {
                p.name.clone()
            } else {
                format!("{}::{}", p.name, t.name)
            };
            let mut externs: BTreeMap<String, String> = STD_CRATES
                .iter()
                .map(|s| ((*s).to_owned(), (*s).to_owned()))
                .collect();
            for d in &p.deps {
                let default = d.package.replace('-', "_");
                let name = match lib_names.get(d.package.as_str()) {
                    Some(lib) if d.extern_name == default => lib.clone(),
                    _ => d.extern_name.clone(),
                };
                externs.insert(name, d.package.clone());
            }
            if t.kind != TargetKind::Lib
                && let Some(lib) = lib_names.get(p.name.as_str())
            {
                externs.insert(lib.clone(), p.name.clone());
            }
            let scope = if t.kind == TargetKind::Test {
                TestScope::PrivateTest
            } else {
                TestScope::Prod
            };
            let modules = scan_target(&base, &t.src, scope, read);
            world.targets.push(Scanned {
                pkg: p,
                base,
                is_integration_test: t.kind == TargetKind::Test,
                externs,
                modules,
            });
        }
    }
    for (ti, t) in world.targets.iter().enumerate() {
        world.local_crates.insert(t.pkg.name.clone());
        let mut t_named = Vec::with_capacity(t.modules.len());
        for (mi, m) in t.modules.iter().enumerate() {
            world.index.entry(m.path.clone()).or_insert((ti, mi));
            let mut m_named = BTreeMap::new();
            for (ui, u) in m.uses.iter().enumerate() {
                if !u.glob
                    && let Some(bind) = u.bind.as_deref()
                {
                    m_named.entry(bind.to_owned()).or_insert(ui);
                }
            }
            t_named.push(m_named);
        }
        world.named_uses.push(t_named);
    }
    world.precompute_globs();
    let mut bindings = BTreeMap::new();
    for (ti, t) in world.targets.iter().enumerate() {
        for (mi, m) in t.modules.iter().enumerate() {
            for u in m.uses.iter().filter(|u| !u.glob) {
                let Some(bind) = u.bind.as_deref().filter(|b| *b != "_") else {
                    continue;
                };
                if let Some(target) = world.resolve(ti, mi, &u.segs, 0, Some(bind), false) {
                    bindings.insert(format!("{}::{bind}", m.path), target);
                }
            }
        }
    }
    world.bindings = bindings;
    world.precompute_globs();

    let as_crates: Vec<&str> = inputs
        .rows
        .iter()
        .filter(|r| r.id == "FF-AS-00")
        .flat_map(|r| r.crates.iter().map(String::as_str))
        .chain(["asupersync"])
        .collect();

    let mut files = BTreeSet::new();
    let mut occurrences = 0;
    let no_lock = BTreeMap::new();
    let mut provs: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (ti, t) in world.targets.iter().enumerate() {
        let ws = workspace_of(&t.pkg.manifest);
        let prov = provs
            .entry(ws.clone())
            .or_insert_with(|| providers(inputs.locks.get(&ws).unwrap_or(&no_lock), inputs.rows))
            .clone();
        for (mi, m) in t.modules.iter().enumerate() {
            files.insert(m.file.clone());
            let layer = inputs.registry.row(&m.path).map(|r| r.layer);
            let m_named = &world.named_uses[ti][mi];
            for o in &m.occs {
                let resolved = if o.bare {
                    let name = o.segs[0].as_str();
                    let named = m_named.contains_key(name);
                    let local = m.children.contains(name) || m.items.contains(name);
                    let glob_ok = o.call.is_some() || name.starts_with(char::is_uppercase);
                    if local || !(named || glob_ok) || t.externs.contains_key(name) && !named {
                        continue;
                    }
                    world.resolve(ti, mi, &o.segs, 0, None, true)
                } else if o.is_use {
                    let skip = m
                        .uses
                        .iter()
                        .find(|u| u.segs == o.segs && u.line == o.line)
                        .and_then(|u| u.bind.as_deref());
                    world.resolve(ti, mi, &o.segs, 0, skip, true)
                } else {
                    world.resolve(ti, mi, &o.segs, 0, None, true)
                };
                let Some(resolved) = resolved else { continue };
                occurrences += 1;
                let canonical = world.rewrite(&resolved);
                let rules = rules_for(
                    &canonical,
                    &m.path,
                    t.is_integration_test,
                    layer,
                    o,
                    inputs,
                    &prov,
                    &as_crates,
                );
                if !rules.is_empty() {
                    findings.insert(Finding {
                        file: m.file.clone(),
                        line: o.line,
                        path: canonical,
                        written: o.segs.join("::"),
                        module: m.path.clone(),
                        layer: layer.map_or("none".to_owned(), |l| l.to_string()),
                        rules,
                    });
                }
            }
        }
    }
    Outcome {
        packages: inputs.packages.len(),
        files: files.len(),
        occurrences,
        findings: findings.into_iter().collect(),
    }
}

// ------------------------------------------------------------------------------------------------ loading

/// An input that cannot be read (exit 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError(pub String);

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A Cargo.lock's packages and the names of their direct dependencies.
pub fn lock_deps(
    file: &str,
    bytes: &[u8],
) -> Result<BTreeMap<String, BTreeSet<String>>, LoadError> {
    let doc = toml::parse(file, bytes).map_err(|v| LoadError(v.to_string()))?;
    let mut out = BTreeMap::new();
    let Some(toml::Value::Array(items)) = doc.root.get("package") else {
        return Ok(out);
    };
    for item in items {
        let toml::Value::Table(t) = item else {
            continue;
        };
        let Some(toml::Value::Str(name)) = t.get("name") else {
            return Err(LoadError(format!("{file}: a [[package]] lacks `name`")));
        };
        let deps = match t.get("dependencies") {
            Some(toml::Value::Array(ds)) => ds
                .iter()
                .filter_map(|d| match d {
                    toml::Value::Str(s) => s.split(' ').next().map(str::to_owned),
                    _ => None,
                })
                .collect(),
            _ => BTreeSet::new(),
        };
        out.entry(name.clone())
            .or_insert_with(BTreeSet::new)
            .extend(deps);
    }
    Ok(out)
}

/// Run the check over the tree at `root`.
pub fn check(root: &Path) -> Result<Outcome, LoadError> {
    let registry = layers::load_registry(root).map_err(|e| LoadError(e.to_string()))?;
    let packages = layers::packages(root).map_err(|e| LoadError(e.to_string()))?;
    let rows = runtime_ids::load_rows(root).map_err(|e| LoadError(e.0))?;
    let mut locks = BTreeMap::new();
    for ws in allowlist::ClosureId::ALL.iter().filter_map(|c| c.root()) {
        if !root.join(ws).join("Cargo.toml").is_file() {
            continue;
        }
        let rel = if ws.is_empty() {
            "Cargo.lock".to_owned()
        } else {
            format!("{ws}/Cargo.lock")
        };
        let bytes = fs::read(root.join(&rel)).map_err(|e| LoadError(format!("{rel}: {e}")))?;
        locks.insert(ws.to_owned(), lock_deps(&rel, &bytes)?);
    }
    let read = |rel: &str| fs::read_to_string(root.join(rel)).ok();
    Ok(evaluate(
        &Inputs {
            registry: &registry,
            packages: &packages,
            rows: &rows,
            locks: &locks,
        },
        &read,
    ))
}

/// The P-8 report GATE-SUB-01 (BD-077) binds.
pub fn json_report(o: &Outcome) -> Vec<u8> {
    let s = |x: &str| p8::Value::str(x);
    let findings = o
        .findings
        .iter()
        .map(|f| {
            p8::Value::object([
                ("code", p8::Value::Int(516)),
                ("file", s(&f.file)),
                ("layer", s(&f.layer)),
                ("line", p8::Value::Int(i128::try_from(f.line).unwrap_or(0))),
                ("module", s(&f.module)),
                ("path", s(&f.path)),
                (
                    "rules",
                    p8::Value::Array(f.rules.iter().map(|r| s(r)).collect()),
                ),
                ("written", s(&f.written)),
            ])
        })
        .collect();
    p8::encode(&p8::Value::object([
        (
            "files",
            p8::Value::Int(i128::try_from(o.files).unwrap_or(0)),
        ),
        ("findings", p8::Value::Array(findings)),
        (
            "occurrences",
            p8::Value::Int(i128::try_from(o.occurrences).unwrap_or(0)),
        ),
        (
            "packages",
            p8::Value::Int(i128::try_from(o.packages).unwrap_or(0)),
        ),
    ]))
    .unwrap_or_default()
}

/// `xtask check-caps [--root DIR] [--json]`: 0 clean, 8 on any 516, 5 on an unreadable input, 2 usage.
pub fn check_command(args: &[String]) -> u8 {
    let (mut root, mut json) = (PathBuf::from("."), false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match (a.as_str(), a == "--root") {
            ("--json", _) => json = true,
            (_, true) => match it.next() {
                Some(v) => root = PathBuf::from(v),
                None => {
                    eprintln!("{USAGE}");
                    return 2;
                }
            },
            _ => {
                eprintln!("{USAGE}");
                return 2;
            }
        }
    }
    let o = match check(&root) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("check-caps: {e}");
            return 5;
        }
    };
    if json {
        println!("{}", String::from_utf8_lossy(&json_report(&o)));
    }
    for f in &o.findings {
        eprintln!("{f}");
    }
    let verdict = if o.findings.is_empty() {
        "ok"
    } else {
        "refused"
    };
    eprintln!(
        "check-caps: {verdict}: {} packages, {} files, {} resolved paths, {} findings",
        o.packages,
        o.files,
        o.occurrences,
        o.findings.len()
    );
    if o.findings.is_empty() { 0 } else { EXIT_CODE }
}

#[cfg(test)]
mod tests;
