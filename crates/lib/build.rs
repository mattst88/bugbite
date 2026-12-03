use std::env;
use std::fs::{self, File};
use std::io::Write;

use vergen_gitcl::{Build, Cargo, Emitter, Gitcl, Rustc};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // create services bundle
    let services_path = format!("{}/services", env!("CARGO_MANIFEST_DIR"));
    bundle_services(&services_path);
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={services_path}");

    // generate version info
    vergen()?;

    Ok(())
}

/// Bundle all services into a single file that is statically injected.
fn bundle_services(path: &str) {
    let out_path = format!("{}/services.toml", env::var("OUT_DIR").unwrap());
    let mut f = File::create(&out_path).unwrap();
    for entry in fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let data = fs::read(&path).unwrap();
        let name = path.file_stem().unwrap().to_str().unwrap();
        writeln!(f, "[{name}]").unwrap();
        f.write_all(&data).unwrap();
    }
}

/// Generate build info using vergen.
fn vergen() -> Result<(), Box<dyn std::error::Error>> {
    let build = Build::builder().build_date(true).build();
    let cargo = Cargo::builder().features(true).target_triple(true).build();
    let gitcl = Gitcl::builder().sha(true).dirty(true).build();
    let rustc = Rustc::builder().semver(true).build();

    Emitter::default()
        .add_instructions(&build)?
        .add_instructions(&cargo)?
        .add_instructions(&gitcl)?
        .add_instructions(&rustc)?
        .emit()?;

    Ok(())
}
