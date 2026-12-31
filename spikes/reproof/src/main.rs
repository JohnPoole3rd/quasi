//! Driver for the Phase-0 incremental-reproof spike (docs/04 §3b, docs/09 D7).
//!
//! Two modes:
//!
//! * `prove` — full proof of the corpus: parse every contract, emit proof
//!   obligations (post + operator families), encode each as SMT-LIB2, and
//!   discharge with Z3. Prints the auto-discharge rate (gate: >= 60%).
//! * `reprove` — incremental reproof: copy the corpus, apply a single
//!   contract edit, and re-prove only the obligations whose identity
//!   (statement + dependency set + solver config) changed. Prints the
//!   re-prove wall-clock (gate: < 1000 ms).
//!
//! Both modes print a machine-readable `STATS ...` line that `run.sh`
//! parses for the gate verdicts.

mod grammar;
mod obligations;
mod smt;

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

/// FNV-1a 64-bit: deterministic obligation identity across runs/processes
/// (std's `DefaultHasher` is randomized per process, so we roll our own).
fn fnv1a64(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

struct Options {
    mode: String,
    contracts: PathBuf,
    work: PathBuf,
}

fn parse_args() -> Result<Options, String> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "prove".to_string());
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut contracts = manifest.join("contracts");
    let mut work = manifest.join(".work");
    while let Some(a) = args.next() {
        match a.as_str() {
            "--contracts" => {
                contracts = PathBuf::from(args.next().ok_or("--contracts needs a value")?)
            }
            "--work" => work = PathBuf::from(args.next().ok_or("--work needs a value")?),
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    match mode.as_str() {
        "prove" | "reprove" => {}
        other => {
            return Err(format!(
                "unknown mode `{other}` (expected `prove` or `reprove`)"
            ))
        }
    }
    Ok(Options {
        mode,
        contracts,
        work,
    })
}

/// One obligation, encoded and ready for the solver.
struct Encoded {
    id: String,
    identity: String,
    script: String,
}

/// Encode one obligation as an SMT-LIB2 validity-check script:
/// `preamble + declares + (assert (and requires (not goal))) + (check-sat)`
/// — the obligation `requires ⟹ goal` is valid iff the antecedent
/// conjoined with the negated goal is unsatisfiable. The obligation
/// identity hashes the statement, its dependency set, and the solver
/// config (docs/04 §3b step 5).
fn encode_obligation(c: &grammar::Contract, o: &obligations::Obligation) -> Result<Encoded, String> {
    let mut syms: HashMap<String, String> = HashMap::new();
    let mut tys: HashMap<String, grammar::Ty> = HashMap::new();
    for p in &c.params {
        syms.insert(p.name.clone(), p.name.clone());
        tys.insert(p.name.clone(), p.ty);
    }
    // `result` is the return value: a free symbol of the declared return
    // sort (substituted by the body below when the contract has one).
    syms.insert("result".into(), "result".into());
    tys.insert("result".into(), c.ret);

    let mut enc = smt::Encoder::new();
    let requires_smt = match &o.requires {
        Some(r) => Some(enc.term(r, &syms, &tys)?),
        None => None,
    };
    let goal = match &c.body {
        Some(b) => obligations::subst_result(&o.goal, b),
        None => o.goal.clone(),
    };
    let goal_smt = enc.term(&goal, &syms, &tys)?;

    let mut deps: Vec<String> = enc.deps.iter().cloned().collect();
    deps.sort();
    // The contract's free symbols (parameters + `result`) need explicit
    // declarations; the encoder only declares uninterpreted applications.
    let mut declares: Vec<String> = enc.declares.iter().cloned().collect();
    for (name, ty) in &tys {
        declares.push(format!("(declare-fun {name} () {})", ty.sort()));
    }
    declares.sort();
    let identity_input = format!(
        "{}|{}|{}|{}|{}|{}",
        o.family.label(),
        requires_smt.as_deref().unwrap_or("true"),
        goal_smt,
        deps.join(","),
        declares.join("\n"),
        smt::SOLVER_CONFIG,
    );
    let identity = format!("{:016x}", fnv1a64(&identity_input));

    let mut script = smt::preamble_for(&enc.deps);
    for d in &declares {
        script.push_str(d);
        script.push('\n');
    }
    // Quantifier-free division instance axioms (Euclidean div/mod).
    for ax in &enc.div_axioms {
        script.push_str(ax);
        script.push('\n');
    }
    match &requires_smt {
        Some(r) => {
            script.push_str(&format!("(assert (and {r} (not {goal_smt})))\n"));
        }
        None => {
            script.push_str(&format!("(assert (not {goal_smt}))\n"));
        }
    }
    script.push_str("(check-sat)\n");
    Ok(Encoded {
        id: o.id.clone(),
        identity,
        script,
    })
}

/// All `*.quasi` files in `dir`, as (stem, source), sorted by filename.
fn corpus(dir: &Path) -> Result<Vec<(String, String)>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("reading {}: {e}", dir.display()))?;
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".quasi"))
        .collect();
    names.sort();
    let mut out = Vec::new();
    for n in names {
        let src =
            std::fs::read_to_string(dir.join(&n)).map_err(|e| format!("reading {n}: {e}"))?;
        let stem = n.trim_end_matches(".quasi").to_string();
        out.push((stem, src));
    }
    Ok(out)
}

/// Write the obligation script and run Z3 on it; returns the verdict line
/// (`unsat` / `sat` / `unknown` / `timeout`).
fn run_z3(script: &str, work: &Path, name: &str) -> Result<String, String> {
    let scripts = work.join("scripts");
    std::fs::create_dir_all(&scripts).map_err(|e| e.to_string())?;
    let path = scripts.join(format!("{name}.smt2"));
    std::fs::write(&path, script).map_err(|e| e.to_string())?;
    let out = Command::new("z3")
        .arg(&path)
        .output()
        .map_err(|e| format!("z3 failed to start (is z3 on PATH?): {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "z3 exited with {:?}: {}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let verdict = stdout
        .lines()
        .map(|l| l.trim())
        .find(|l| !l.is_empty())
        .unwrap_or("unknown")
        .to_string();
    Ok(verdict)
}

fn load_cache(path: &Path) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    if let Ok(text) = std::fs::read_to_string(path) {
        for line in text.lines() {
            let mut it = line.split_whitespace();
            if let (Some(h), Some(v)) = (it.next(), it.next()) {
                map.insert(h.to_string(), v.to_string());
            }
        }
    }
    map
}

fn save_cache(path: &Path, map: &BTreeMap<String, String>) -> Result<(), String> {
    let mut s = String::new();
    for (h, v) in map {
        s.push_str(h);
        s.push(' ');
        s.push_str(v);
        s.push('\n');
    }
    std::fs::write(path, s).map_err(|e| e.to_string())
}

/// Full proof of the corpus: every obligation goes to Z3; the verdicts are
/// recorded in the proof cache keyed by obligation identity.
fn prove(contracts: &Path, work: &Path) -> Result<(), String> {
    let files = corpus(contracts)?;
    if files.is_empty() {
        return Err(format!("no .quasi contracts in {}", contracts.display()));
    }
    let cache_path = work.join("proof-cache.txt");
    let mut cache = BTreeMap::new();
    let (mut total, mut discharged) = (0usize, 0usize);
    for (stem, src) in &files {
        let c = grammar::parse(src, stem)?;
        let obs = obligations::obligations_for(&c);
        println!("contract {stem}: {} obligation(s)", obs.len());
        for o in &obs {
            let enc = encode_obligation(&c, o)?;
            let verdict = run_z3(&enc.script, work, &format!("{stem}--{}", enc.id))?;
            let kind = if verdict == "unsat" {
                "auto-discharged"
            } else {
                "open"
            };
            println!("  {} {} [{kind}]", o.id, verdict);
            cache.insert(enc.identity.clone(), verdict.clone());
            total += 1;
            if verdict == "unsat" {
                discharged += 1;
            }
        }
    }
    save_cache(&cache_path, &cache)?;
    let rate = if total == 0 {
        0.0
    } else {
        100.0 * discharged as f64 / total as f64
    };
    println!(
        "STATS contracts={} obligations={} discharged={} rate={:.1}",
        files.len(),
        total,
        discharged,
        rate
    );
    Ok(())
}

/// Deterministic single-contract edit: bump the first integer literal that
/// appears in code (comments are skipped) by one. Keeps the contract
/// parseable while changing its obligation identities — the incremental
/// edit the D7 gate measures (docs/09 §D7).
fn bump_first_literal(src: &str) -> Result<String, String> {
    let chars: Vec<char> = src.chars().collect();
    let n = chars.len();
    let mut i = 0;
    let mut in_comment = false;
    while i < n {
        let c = chars[i];
        if in_comment {
            if c == '\n' {
                in_comment = false;
            }
            i += 1;
            continue;
        }
        if c == '/' && i + 1 < n && chars[i + 1] == '/' {
            in_comment = true;
            i += 2;
            continue;
        }
        if c.is_numeric() {
            let prev_ident = i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
            if !prev_ident {
                let mut j = i;
                let mut num = String::new();
                while j < n && chars[j].is_numeric() {
                    num.push(chars[j]);
                    j += 1;
                }
                let next_ident = j < n && (chars[j].is_alphanumeric() || chars[j] == '_');
                if !next_ident {
                    let v: i64 = num
                        .parse()
                        .map_err(|_| format!("literal `{num}` too large to edit"))?;
                    let mut out: String = chars[..i].iter().collect();
                    out.push_str(&(v + 1).to_string());
                    out.extend(chars[j..].iter());
                    return Ok(out);
                }
            }
            // Digits inside an identifier (e.g. `l2`): skip past the run.
            while i < n && chars[i].is_numeric() {
                i += 1;
            }
            continue;
        }
        i += 1;
    }
    Err("no integer literal found in code to edit".to_string())
}

/// Incremental reproof: baseline cache must exist (built if missing), then
/// a single contract edit is applied to a working copy and only the
/// obligations whose identity changed go back to Z3. The wall-clock of the
/// re-prove phase (after the edit) is the D7 gate number.
fn reprove(contracts: &Path, work: &Path) -> Result<(), String> {
    let cache_path = work.join("proof-cache.txt");
    // Baseline proof — outside the incremental clock.
    if !cache_path.exists() {
        println!("(no baseline cache — proving the full corpus first)");
        prove(contracts, work)?;
    }
    let corpus_copy = work.join("reprove-corpus");
    if corpus_copy.exists() {
        std::fs::remove_dir_all(&corpus_copy).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(&corpus_copy).map_err(|e| e.to_string())?;
    let files = corpus(contracts)?;
    if files.is_empty() {
        return Err(format!("no .quasi contracts in {}", contracts.display()));
    }
    for (stem, src) in &files {
        std::fs::write(corpus_copy.join(format!("{stem}.quasi")), src)
            .map_err(|e| e.to_string())?;
    }
    // The single edit: first contract, first code integer literal bumped.
    let edited = files.first().expect("corpus checked non-empty above");
    let new_src = bump_first_literal(&edited.1)?;
    std::fs::write(
        corpus_copy.join(format!("{}.quasi", edited.0)),
        &new_src,
    )
    .map_err(|e| e.to_string())?;
    println!(
        "edit applied: {} (first integer literal in code bumped by 1)",
        edited.0
    );

    let start = Instant::now();
    let mut cache = load_cache(&cache_path);
    let (mut total, mut hits, mut runs) = (0usize, 0usize, 0usize);
    let edited_files = corpus(&corpus_copy)?;
    for (stem, src) in &edited_files {
        let c = grammar::parse(src, stem)?;
        for o in &obligations::obligations_for(&c) {
            let enc = encode_obligation(&c, o)?;
            total += 1;
            if cache.contains_key(&enc.identity) {
                hits += 1;
            } else {
                runs += 1;
                let verdict = run_z3(&enc.script, work, &format!("{stem}--{}-edit", enc.id))?;
                cache.insert(enc.identity.clone(), verdict);
            }
        }
    }
    let wall_ms = start.elapsed().as_millis();
    save_cache(&cache_path, &cache)?;
    println!(
        "STATS wall_ms={wall_ms} hits={hits} reproof_runs={runs} obligations={total}"
    );
    Ok(())
}

fn main() {
    let opts = match parse_args() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}");
            eprintln!("usage: quasi-reproof-spike [prove|reprove] [--contracts DIR] [--work DIR]");
            std::process::exit(2);
        }
    };
    let res = match opts.mode.as_str() {
        "prove" => prove(&opts.contracts, &opts.work),
        _ => reprove(&opts.contracts, &opts.work),
    };
    if let Err(e) = res {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The obligation script must declare every free symbol it uses:
    /// parameters and `result`, not just uninterpreted applications.
    #[test]
    fn script_declares_params_and_result() {
        let c = grammar::parse(
            "pub fn f(rows: u64, per_page: u64) -> u64 \
             requires { rows >= 0 } \
             ensures  { result >= 0 } \
             { (rows + per_page - 1) / per_page }",
            "t",
        )
        .unwrap();
        let obs = obligations::obligations_for(&c);
        let enc = encode_obligation(&c, &obs[0]).unwrap();
        assert!(enc.script.contains("(declare-fun rows () Int)"));
        assert!(enc.script.contains("(declare-fun per_page () Int)"));
        assert!(enc.script.contains("(declare-fun result () Int)"));
        // Identity covers statement + dependency set + solver config.
        assert_eq!(enc.identity.len(), 16);
        // Validity check: antecedent conjoined with the negated goal
        // (unsat => the obligation is valid).
        assert!(enc.script.contains("(assert (and (>= rows 0) (not "));
        // Division is Euclidean (qdiv), not Z3's uninterpreted `/`.
        assert!(enc.script.contains("(declare-fun qdiv (Int Int) Int)"));
        assert!(!enc.script.contains("(/ "));
    }
}
