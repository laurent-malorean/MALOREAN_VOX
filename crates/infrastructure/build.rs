//! Construit les programmes Swift de l'adaptateur et les appuis des tests de niveau 3 :
//! - `vox-clavier` (écoute du clavier), chemin dans `VOX_CLAVIER` ;
//! - `vox-simulateur` (événements simulés du clavier), chemin dans `VOX_SIMULATEUR` ;
//! - `Cible.app` (application cible de test, signée localement), chemin dans `VOX_CIBLE`.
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

fn swift(source: &str, output: &Path) -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={source}");
    run(Command::new("swiftc")
        .args(["-O", "-swift-version", "5", source, "-o"])
        .arg(output))
}

fn main() -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let clavier = out.join("vox-clavier");
    swift("swift/vox-clavier.swift", &clavier)?;
    println!("cargo:rustc-env=VOX_CLAVIER={}", clavier.display());

    let simulateur = out.join("vox-simulateur");
    swift("swift/tests/vox-simulateur.swift", &simulateur)?;
    println!("cargo:rustc-env=VOX_SIMULATEUR={}", simulateur.display());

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
