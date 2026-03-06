use anyhow::{Context, Result};
use secretspec::Secrets;

secretspec_derive::declare_secrets!("secretspec.toml");

pub struct Config {
    pub token: String,
}

fn profile_enum(sandbox: bool) -> Profile {
    if sandbox {
        Profile::Sandbox
    } else {
        Profile::Default
    }
}

impl Config {
    pub fn load(sandbox: bool) -> Result<Self> {
        let resolved = SecretSpec::load(None::<&str>, Some(profile_enum(sandbox)))
            .map_err(|e| {
                anyhow::anyhow!(
                    "{e}\n\n\
                     Run `wise login` to set your API token, or:\n  \
                     secretspec set WISE_API_TOKEN"
                )
            })?;

        Ok(Config {
            token: resolved.secrets.wise_api_token
                .clone()
                .context("WISE_API_TOKEN is not set")?,
        })
    }
}

/// Set WISE_API_TOKEN interactively via the secretspec library
pub fn login(sandbox: bool) -> Result<()> {
    let profile = if sandbox { "sandbox" } else { "default" };

    println!("Setting Wise API token (profile: {profile})");
    println!("Generate a token at: Wise.com → Business → Account → Integrations → API tokens\n");

    let mut spec = Secrets::load().context("Failed to load secretspec.toml")?;
    spec.set_profile(profile);
    spec.set("WISE_API_TOKEN", None)
        .context("Failed to set WISE_API_TOKEN")?;

    println!("\nToken saved. Run `wise profiles` to verify.");

    Ok(())
}

/// Remove the token by overwriting it with a placeholder
pub fn logout(sandbox: bool) -> Result<()> {
    let profile = if sandbox { "sandbox" } else { "default" };

    let mut spec = Secrets::load().context("Failed to load secretspec.toml")?;
    spec.set_profile(profile);
    spec.set("WISE_API_TOKEN", Some("REMOVED".to_string()))
        .context("Failed to remove WISE_API_TOKEN")?;

    println!("Token removed (profile: {profile}).");

    Ok(())
}
