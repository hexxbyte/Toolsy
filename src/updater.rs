use std::sync::Arc;

use ship_shape::{
	InstallKind, UpdateChannel as ShipChannel, UpdaterConfig,
	ui::{CheckTrigger, run_update_check},
};
use wxdragon::prelude::*;

use crate::config::{UpdateChannel, home};

const GITHUB_REPO: &str = "hexxbyte/Toolsy";
/// The public half of the key that signs releases. `xtask release` signs with the secret half.
const MINISIGN_KEY: &str = "RWQSCBUA8bT2UjyLBmGKr9WYXCldLefCmUTvVduuhwSB07Gc88ESf5Fm";

// Must match the suffix `xtask` gives the assets: `toolsy-x64.zip` and `toolsy_setup-x64.exe`.
#[cfg(target_arch = "aarch64")]
const ASSET_SUFFIX: &str = "-arm64";
#[cfg(not(target_arch = "aarch64"))]
const ASSET_SUFFIX: &str = "-x64";

/// Checks for an update on `channel`. A `silent` check, such as the one at startup, only says
/// anything when an update is available.
pub fn check(parent: &Frame, silent: bool, channel: UpdateChannel) {
	let kind =
		if home().kind() == homeport::InstallKind::Installed { InstallKind::Installer } else { InstallKind::Portable };
	let config = UpdaterConfig::new(GITHUB_REPO, "toolsy", "Toolsy", MINISIGN_KEY, env!("CARGO_PKG_VERSION"))
		.with_commit(env!("TOOLSY_COMMIT_HASH"))
		.with_install_kind(kind)
		.with_user_agent(concat!("Toolsy/", env!("CARGO_PKG_VERSION")))
		.with_asset_suffix(ASSET_SUFFIX);
	let channel = match channel {
		UpdateChannel::Stable => ShipChannel::Stable,
		UpdateChannel::Dev => ShipChannel::Dev,
	};
	let trigger = if silent { CheckTrigger::Automatic } else { CheckTrigger::Manual };
	run_update_check(Arc::new(config), parent, channel, trigger);
}
