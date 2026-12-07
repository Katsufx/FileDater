//! Embarque l'icône de FileDater dans l'exécutable Windows.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/filedater.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let icon = manifest.join("assets").join("filedater.ico");
    if !icon.is_file() {
        println!("cargo:warning=assets/filedater.ico manquant : l'exe n'aura pas d'icône");
        return;
    }

    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let rc = out.join("filedater.rc");
    // Copie l'icône dans OUT_DIR : le chemin relatif fonctionne pour windres
    // comme pour rc.exe, même si le dossier source contient espaces ou accents.
    fs::copy(&icon, out.join("filedater.ico")).expect("copie de l'icône");
    fs::write(&rc, "IDI_ICON1 ICON \"filedater.ico\"\n").expect("écriture du script RC");

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    match target_env.as_str() {
        "gnu" => {
            let windres = env::var("WINDRES").unwrap_or_else(|_| "windres".to_string());
            let object = out.join("filedater-icon.o");
            let status = Command::new(&windres)
                .current_dir(&out)
                .arg("-i")
                .arg(&rc)
                .arg("-o")
                .arg(&object)
                .args(["-O", "coff"])
                .status()
                .unwrap_or_else(|error| panic!("windres introuvable : {error}"));
            assert!(status.success(), "windres a échoué");
            println!("cargo:rustc-link-arg-bins={}", object.display());
        }
        "msvc" => {
            let rc_exe = env::var("RC").unwrap_or_else(|_| "rc.exe".to_string());
            let resource = out.join("filedater-icon.res");
            let status = Command::new(&rc_exe)
                .current_dir(&out)
                .arg("/nologo")
                .arg("/fo")
                .arg(&resource)
                .arg(&rc)
                .status()
                .unwrap_or_else(|error| panic!("rc.exe introuvable : {error}"));
            assert!(status.success(), "rc.exe a échoué");
            println!("cargo:rustc-link-arg-bins={}", resource.display());
        }
        _ => {}
    }
}
