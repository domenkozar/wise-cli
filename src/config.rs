use anyhow::{Context, Result};
use secretspec::Secrets;
use std::process::Command;

secretspec_derive::declare_secrets!("secretspec.toml");

pub struct Config {
    pub token: String,
}

impl Config {
    pub fn load(sandbox: bool) -> Result<Self> {
        let profile = if sandbox { "sandbox" } else { "default" };

        let mut spec = Secrets::load().context("Failed to load secretspec.toml")?;
        spec.set_profile(profile);

        let secrets = match spec.validate()? {
            Ok(validated) => validated,
            Err(errors) => {
                anyhow::bail!(
                    "Missing secrets: {errors}\n\n\
                     Run `wise login` to set your API token, or:\n  \
                     secretspec set WISE_API_TOKEN"
                );
            }
        };

        let token = secrets
            .resolved
            .secrets
            .get("WISE_API_TOKEN")
            .context("WISE_API_TOKEN not found in resolved secrets")?
            .expose_secret()
            .to_string();

        Ok(Config { token })
    }
}

/// Run `secretspec set WISE_API_TOKEN` interactively
pub fn login(sandbox: bool) -> Result<()> {
    let profile = if sandbox { "sandbox" } else { "default" };

    println!("Setting Wise API token (profile: {profile})");
    println!("Generate a token at: Wise.com → Business → Account → Integrations → API tokens\n");

    let status = Command::new("secretspec")
        .args(["set", "WISE_API_TOKEN", "--profile", profile])
        .status()
        .context(
            "Failed to run `secretspec`. Is it installed?\n  \
             Install: https://secretspec.dev/quick-start/",
        )?;

    if status.success() {
        println!("\n✓ Token saved. Run `wise profiles` to verify.");
    } else {
        anyhow::bail!("secretspec set failed");
    }

    Ok(())
}

/// Remove the token via secretspec
pub fn logout(sandbox: bool) -> Result<()> {
    let profile = if sandbox { "sandbox" } else { "default" };

    let status = Command::new("secretspec")
        .args(["unset", "WISE_API_TOKEN", "--profile", profile])
        .status()
        .context("Failed to run `secretspec`")?;

    if status.success() {
        println!("✓ Token removed (profile: {profile}).");
    } else {
        anyhow::bail!("secretspec unset failed");
    }

    Ok(())
}
