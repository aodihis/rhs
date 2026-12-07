use std::collections::BTreeMap;

use age::secrecy::{ExposeSecret, SecretString};
use anyhow::{Context, Result};

use super::{Secrets, crypto, validate_name};

/// Encrypts secrets for the holder of the private key matching `public_key`.
pub fn seal(secrets: &Secrets, public_key: &str) -> Result<Vec<u8>> {
    let values: BTreeMap<&str, &str> = secrets
        .iter()
        .map(|(name, value)| (name.as_str(), value.expose_secret()))
        .collect();

    crypto::encrypt(public_key, &serde_json::to_vec(&values)?)
}

pub fn open(bundle: &[u8], private_key: &SecretString) -> Result<Secrets> {
    let plaintext = crypto::decrypt(private_key, bundle).context("cannot decrypt the bundle")?;
    let values: BTreeMap<String, String> = serde_json::from_slice(&plaintext)?;

    values
        .into_iter()
        .map(|(name, value)| {
            validate_name(&name)?;

            Ok((name, value.into()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use age::secrecy::ExposeSecret;

    use super::{open, seal};
    use crate::vault::crypto::generate_key;

    #[test]
    fn opens_only_with_the_matching_key() {
        let (key, public_key) = generate_key();
        let (other, _) = generate_key();
        let bundle = seal(&vec![("TOKEN".into(), "value-1".into())], &public_key).unwrap();

        let secrets = open(&bundle, &key).unwrap();

        assert_eq!(secrets[0].0, "TOKEN");
        assert_eq!(secrets[0].1.expose_secret(), "value-1");
        assert!(open(&bundle, &other).is_err());
    }
}
