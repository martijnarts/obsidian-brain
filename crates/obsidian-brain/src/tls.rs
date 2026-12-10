//! TLS for the outbound HTTP clients.

/// Sets aws-lc-rs as the process-wide rustls provider, which offers the
/// X25519MLKEM768 post-quantum key exchange. reqwest builds no client without
/// a process-wide provider.
pub fn install_crypto_provider() {
    // Only the first call sets the provider; later calls find it set.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
}

/// A default reqwest client on the aws-lc-rs provider.
pub fn http_client() -> reqwest::Client {
    install_crypto_provider();
    reqwest::Client::new()
}
