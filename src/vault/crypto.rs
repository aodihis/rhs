use age::secrecy::{ExposeSecret, SecretString};
use age::{pq, scrypt};
use anyhow::{Result, anyhow};

/// Returns a new private key and its public key.
pub fn generate_key() -> (SecretString, String) {
    let identity = pq::Identity::generate();

    (identity.to_string(), identity.to_public().to_string())
}

pub fn encrypt(public_key: &str, plaintext: &[u8]) -> Result<Vec<u8>> {
    Ok(age::encrypt(&recipient(public_key)?, plaintext)?)
}

pub fn check_public_key(public_key: &str) -> Result<()> {
    recipient(public_key)?;

    Ok(())
}

fn recipient(public_key: &str) -> Result<pq::Recipient> {
    public_key
        .parse()
        .map_err(|error| anyhow!("invalid public key: {error}"))
}

pub fn decrypt(private_key: &SecretString, ciphertext: &[u8]) -> Result<Vec<u8>> {
    let identity: pq::Identity = private_key
        .expose_secret()
        .trim()
        .parse()
        .map_err(|error| anyhow!("invalid private key: {error}"))?;

    Ok(age::decrypt(&identity, ciphertext)?)
}

/// Encrypts a private key with a passphrase.
pub fn lock_key(private_key: &SecretString, passphrase: &SecretString) -> Result<Vec<u8>> {
    let recipient = scrypt::Recipient::new(passphrase.clone());

    Ok(age::encrypt(
        &recipient,
        private_key.expose_secret().as_bytes(),
    )?)
}

pub fn unlock_key(locked_key: &[u8], passphrase: &SecretString) -> Result<SecretString> {
    let identity = scrypt::Identity::new(passphrase.clone());
    let key = age::decrypt(&identity, locked_key).map_err(|_| anyhow!("wrong passphrase"))?;

    Ok(String::from_utf8(key)?.into())
}
