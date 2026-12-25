use std::{
	env,
	error::Error,
	path::{Path, PathBuf},
	process::ExitCode,
};

use shipfitter::{
	host_arch_suffix,
	package::{Zip, cargo_build_release, inno_setup},
	sign::Minisign,
};

fn main() -> ExitCode {
	if env::args().nth(1).as_deref() != Some("release") {
		println!("Tasks:");
		println!("	release  Build the release executable, then package a portable zip and an installer");
		return ExitCode::SUCCESS;
	}
	// Printed here instead of returned from main, which would print it with Debug.
	if let Err(error) = release() {
		eprintln!("Error: {error}");
		return ExitCode::FAILURE;
	}
	ExitCode::SUCCESS
}

fn project_root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask lives in a folder of the project").to_path_buf()
}

fn release() -> Result<(), Box<dyn Error>> {
	let root = project_root();
	cargo_build_release(&root, &["toolsy"])?;
	let target_dir = root.join("target/release");
	let exe = target_dir.join("toolsy.exe");
	if !exe.exists() {
		return Err("toolsy.exe not found after the build".into());
	}
	let arch = host_arch_suffix();
	let zip_path = target_dir.join(format!("toolsy-{arch}.zip"));
	let mut zip = Zip::create(&zip_path)?;
	// build.rs converts doc/readme.md to HTML next to the executable.
	zip.file(&exe, "toolsy.exe")?.file(&target_dir.join("readme.html"), "readme.html")?;
	zip.finish()?;
	println!("Created portable zip: {}", zip_path.display());
	let mut files = vec![zip_path];
	// build.rs writes the script from toolsy.iss.in next to the executable.
	if inno_setup(&target_dir.join("toolsy.iss"))? {
		let setup_path = target_dir.join(format!("toolsy_setup-{arch}.exe"));
		println!("Created installer: {}", setup_path.display());
		files.push(setup_path);
	}
	// The updater refuses a download that has no signature beside it.
	if let Some(signer) = Minisign::from_env()? {
		for file in &files {
			println!("Signed: {}", signer.sign(file)?.display());
		}
	} else {
		println!("MINISIGN_KEY is not set, so the files are unsigned and the updater will not install them.");
	}
	Ok(())
}
