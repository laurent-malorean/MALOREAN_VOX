//! Construit les programmes Swift de l'adaptateur et les appuis des tests de niveau 3 :
//! - `vox-clavier` (écoute du clavier), chemin dans `VOX_CLAVIER` ;
//! - `vox-moteur` (moteur de dictée, macOS 26), chemin dans `VOX_MOTEUR` ;
//! - `vox-simulateur` (événements simulés du clavier), chemin dans `VOX_SIMULATEUR` ;
//! - `vox-saisie-securisee` (saisie sécurisée tenue par un programme d'aide), chemin dans `VOX_SAISIE_SECURISEE` ;
//! - `vox-releve-macos` (langues transcrites et micro par défaut, lus auprès de macOS par les tests, macOS 26), chemin
//!   dans `VOX_RELEVE_MACOS` ;
//! - `Cible.app` (application cible de test, signée localement), chemin dans `VOX_CIBLE` ;
//! - `vox-pilote` (pilote des tests du niveau 4, `tools/pilote/vox-pilote.swift`), chemin dans `VOX_PILOTE`.
//!
//! Un programme n'est reconstruit que si sa source change. Un échec de `swiftc` fait échouer la construction.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn run(command: &mut Command) -> Result<(), Box<dyn Error>> {
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("échec de {command:?} : {status}").into())
    }
}

/// Fichier d'informations de `vox-moteur` (texte de la demande d'accès au micro).
const MOTEUR_PLIST: &str = "swift/vox-moteur-Info.plist";

/// L'architecture visée, au nom que lui donne `swiftc`.
fn swift_arch() -> Result<&'static str, Box<dyn Error>> {
    match std::env::var("CARGO_CFG_TARGET_ARCH")?.as_str() {
        "aarch64" => Ok("arm64"),
        "x86_64" => Ok("x86_64"),
        other => Err(format!("architecture non prise en charge : {other}").into()),
    }
}

fn swift(source: &str, output: &Path) -> Result<(), Box<dyn Error>> {
    swift_with(source, output, &[])
}

fn swift_with(source: &str, output: &Path, extra: &[&str]) -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={source}");
    run(Command::new("swiftc")
        .args(["-O", "-swift-version", "5"])
        .args(extra)
        .args([source, "-o"])
        .arg(output))
}

fn main() -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let clavier = out.join("vox-clavier");
    swift("swift/vox-clavier.swift", &clavier)?;
    println!("cargo:rustc-env=VOX_CLAVIER={}", clavier.display());

    // SpeechAnalyzer exige macOS 26 ; le texte de la demande d'accès au micro est lié au programme.
    let moteur = out.join("vox-moteur");
    let target = format!("{}-apple-macos26.0", swift_arch()?);
    println!("cargo:rerun-if-changed={MOTEUR_PLIST}");
    swift_with(
        "swift/vox-moteur.swift",
        &moteur,
        &[
            "-parse-as-library",
            "-target",
            &target,
            "-Xlinker",
            "-sectcreate",
            "-Xlinker",
            "__TEXT",
            "-Xlinker",
            "__info_plist",
            "-Xlinker",
            MOTEUR_PLIST,
        ],
    )?;
    println!("cargo:rustc-env=VOX_MOTEUR={}", moteur.display());

    let simulateur = out.join("vox-simulateur");
    swift("swift/tests/vox-simulateur.swift", &simulateur)?;
    println!("cargo:rustc-env=VOX_SIMULATEUR={}", simulateur.display());

    let saisie_securisee = out.join("vox-saisie-securisee");
    swift("swift/tests/vox-saisie-securisee.swift", &saisie_securisee)?;
    println!(
        "cargo:rustc-env=VOX_SAISIE_SECURISEE={}",
        saisie_securisee.display()
    );

    let releve = out.join("vox-releve-macos");
    swift_with(
        "swift/tests/vox-releve-macos.swift",
        &releve,
        &["-parse-as-library", "-target", &target],
    )?;
    println!("cargo:rustc-env=VOX_RELEVE_MACOS={}", releve.display());

    let pilote = out.join("vox-pilote");
    swift("../../tools/pilote/vox-pilote.swift", &pilote)?;
    println!("cargo:rustc-env=VOX_PILOTE={}", pilote.display());

    let cible = out.join("Cible.app");
    let contents = cible.join("Contents");
    fs::create_dir_all(contents.join("MacOS"))?;
    println!("cargo:rerun-if-changed=swift/tests/CibleInfo.plist");
    fs::copy("swift/tests/CibleInfo.plist", contents.join("Info.plist"))?;
    swift(
        "swift/tests/cible.swift",
        &contents.join("MacOS").join("cible"),
    )?;
    run(Command::new("codesign")
        .args(["--force", "--sign", "-"])
        .arg(&cible))?;
    println!("cargo:rustc-env=VOX_CIBLE={}", cible.display());
    Ok(())
}
