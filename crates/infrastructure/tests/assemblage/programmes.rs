//! `program_beside` : le programme rangé à côté de l'exécutable de l'application (paquet `.app`), sinon celui
//! construit par `cargo` (plan technique, `programs.rs`).

use infrastructure::programs::program_beside;
use std::fs;
use std::path::{Path, PathBuf};

/// Un dossier neuf dans `tmp/` du projet, qui joue `Contents/MacOS` d'un paquet.
fn bundle_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tmp/tests-programmes")
        .join(format!("{name}-{}", std::process::id()));
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("ancien dossier retiré");
    }
    fs::create_dir_all(&dir).expect("dossier du paquet");
    dir
}

const BUILT: &str = "/chemin/de/construction/vox-moteur";

#[test]
fn the_program_beside_the_executable_is_taken() {
    let dir = bundle_dir("a-cote");
    fs::write(dir.join("malorean-vox"), "").expect("exécutable");
    fs::write(dir.join("vox-moteur"), "").expect("programme rangé");

    let program = program_beside(
        Some(&dir.join("malorean-vox")),
        "vox-moteur",
        Path::new(BUILT),
    );

    assert_eq!(program, dir.join("vox-moteur"));
}

#[test]
fn without_the_program_beside_the_built_one_is_taken() {
    let dir = bundle_dir("absent");
    fs::write(dir.join("malorean-vox"), "").expect("exécutable");
    fs::write(dir.join("vox-clavier"), "").expect("autre programme");

    let program = program_beside(
        Some(&dir.join("malorean-vox")),
        "vox-moteur",
        Path::new(BUILT),
    );

    assert_eq!(program, PathBuf::from(BUILT));
}

#[test]
fn a_folder_with_the_program_name_is_not_the_program() {
    let dir = bundle_dir("dossier");
    fs::create_dir_all(dir.join("vox-moteur")).expect("dossier homonyme");

    let program = program_beside(
        Some(&dir.join("malorean-vox")),
        "vox-moteur",
        Path::new(BUILT),
    );

    assert_eq!(program, PathBuf::from(BUILT));
}

#[test]
fn without_a_known_executable_the_built_program_is_taken() {
    assert_eq!(
        program_beside(None, "vox-moteur", Path::new(BUILT)),
        PathBuf::from(BUILT)
    );
}
