use embed_manifest::{
	embed_manifest,
	manifest::{ActiveCodePage, DpiAwareness, SupportedOS::Windows10},
	new_manifest,
};
use shipfitter::{
	build::{configure_file, embed_commit_info, target_profile_dir},
	docs::{Page, convert},
};

fn main() {
	// The updater tells development builds apart by commit.
	embed_commit_info("TOOLSY");
	if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
		embed_manifest(
			new_manifest("Toolsy")
				.supported_os(Windows10..=Windows10)
				.active_code_page(ActiveCodePage::Utf8)
				.dpi_awareness(DpiAwareness::PerMonitorV2),
		)
		.expect("unable to embed manifest");
	}
	// The installer script is written next to the executable, where Inno Setup finds toolsy.exe.
	if let Some(target_dir) = target_profile_dir() {
		configure_file("toolsy.iss.in".as_ref(), &target_dir.join("toolsy.iss"), &[])
			.expect("unable to write installer script");
		// The user manual, next to the executable so the archive and the installer can include it.
		convert("doc/readme.md".as_ref(), &target_dir.join("readme.html"), &Page { lang: "en", ..Page::default() })
			.expect("unable to convert the user manual");
	}
	println!("cargo:rerun-if-changed=doc");
	println!("cargo:rerun-if-changed=toolsy.iss.in");
	println!("cargo:rerun-if-changed=build.rs");
}
