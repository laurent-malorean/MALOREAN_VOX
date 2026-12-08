//! Tests de l'interface AppKit sur le fil principal : panneau d'écoute, icône et menu, passage au fil principal
//! (barrière), et tests du niveau 3 sur le dessin réel (`mac: …`, joués par le lanceur de tests).
//!
//! Harnais minimal, sans libtest (qui fait tourner chaque test sur un autre fil) : il répond à nextest comme libtest
//! (`--list --format terse`, `--ignored`, `--include-ignored`, `--exact <nom>`) et fait tourner chaque test choisi sur
//! le fil principal. Un test qui échoue s'arrête par une assertion, comme sous `#[test]`.
// exception: clippy::expect_used — harnais de test sans libtest : le test qui échoue s'arrête, comme sous #[test] (clippy.toml) — revoir: 2027-03-01
#![expect(clippy::expect_used, reason = "code de test")]

mod accueil;
mod affichage;
mod icone;
mod niveau3;
mod panneau;
mod raccourci;
mod reglages;
mod reglages_autorisations;
mod reglages_clavier;
mod reglages_faux;
mod support;

use objc2::MainThreadMarker;
use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Un test : son nom, sa raison d'être non exécuté hors du lanceur (niveau 3), et son corps.
struct Case {
    name: &'static str,
    mac_only: Option<&'static str>,
    run: fn(MainThreadMarker),
}

const fn test(name: &'static str, run: fn(MainThreadMarker)) -> Case {
    Case {
        name,
        mac_only: None,
        run,
    }
}

const fn mac(name: &'static str, reason: &'static str, run: fn(MainThreadMarker)) -> Case {
    Case {
        name,
        mac_only: Some(reason),
        run,
    }
}

fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    cases.extend(panneau::cases());
    cases.extend(icone::cases());
    cases.extend(affichage::cases());
    cases.extend(raccourci::cases());
    cases.extend(reglages::cases());
    cases.extend(reglages_autorisations::cases());
    cases.extend(reglages_clavier::cases());
    cases.extend(niveau3::cases());
    cases.extend(accueil::cases());
    cases
}

/// Un test au moins a échoué, ou le compte rendu n'a pas pu être écrit.
#[derive(Debug)]
struct Failed;

fn main() -> Result<(), Failed> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().any(|arg| arg == name);
    let names: Vec<&String> = args.iter().filter(|arg| !arg.starts_with("--")).collect();
    let cases = cases();
    let mut out = String::new();
    if flag("--list") {
        for case in cases
            .iter()
            .filter(|case| !flag("--ignored") || case.mac_only.is_some())
        {
            out.push_str(case.name);
            out.push_str(": test\n");
        }
        return finish(&out, true);
    }
    let Some(mtm) = MainThreadMarker::new() else {
        return finish("le harnais ne tourne pas sur le fil principal\n", false);
    };
    let chosen = cases.iter().filter(|case| {
        let named = names.is_empty()
            || names.iter().any(|name| {
                if flag("--exact") {
                    case.name == name.as_str()
                } else {
                    case.name.contains(name.as_str())
                }
            });
        let wanted = if flag("--ignored") {
            case.mac_only.is_some()
        } else {
            flag("--include-ignored") || case.mac_only.is_none()
        };
        named && wanted
    });
    let mut passed = true;
    for case in chosen {
        let ok = catch_unwind(AssertUnwindSafe(|| (case.run)(mtm))).is_ok();
        out.push_str(&format!(
            "test {} ... {}\n",
            case.name,
            if ok { "ok" } else { "FAILED" }
        ));
        passed &= ok;
    }
    let skipped = cases
        .iter()
        .filter(|case| case.mac_only.is_some() && !flag("--ignored") && !flag("--include-ignored"));
    for case in skipped {
        out.push_str(&format!(
            "test {} ... ignored, {}\n",
            case.name,
            case.mac_only.unwrap_or_default()
        ));
    }
    finish(&out, passed)
}

fn finish(out: &str, passed: bool) -> Result<(), Failed> {
    let written = std::io::stdout().lock().write_all(out.as_bytes()).is_ok();
    if passed && written {
        Ok(())
    } else {
        Err(Failed)
    }
}
