//! The PM Package Builder: everything is in the library, as KaraokeMachine's.

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    pm_package_builder::run(pm_package_builder::Cli::parse(std::env::args().skip(1))?)
}
