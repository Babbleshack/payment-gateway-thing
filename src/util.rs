use tracing_subscriber::{fmt, EnvFilter};

/// Helper for starting tracing
pub fn setup_observability() {
    fmt::Subscriber::builder()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
}

#[allow(dead_code)]
pub fn setup_testing_logs() {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .finish();
    let _ = tracing::subscriber::set_default(subscriber);
}
