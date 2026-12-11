use jambubiji_laravel::JambubijiServiceProvider;
use laravel::foundation::{Application, ApplicationBuilder};
use nanasmadu_laravel::NanasMaduServiceProvider;
use salakbali_laravel::SalakBaliServiceProvider;
use sawomatang_laravel::SawoMatangServiceProvider;
use sirsakratu_laravel::SirsakRatuServiceProvider;

/// Build the test application shared by the package's integration tests.
pub fn configure() -> ApplicationBuilder {
    let builder = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(SawoMatangServiceProvider);
            providers.add(SalakBaliServiceProvider);
            providers.add(NanasMaduServiceProvider);
            providers.add(JambubijiServiceProvider);
            providers.add(SirsakRatuServiceProvider);
        })
        .refresh_database();

    match std::env::var("TEST_DATABASE_URL") {
        Ok(url) if !url.is_empty() => {
            let driver = if url.starts_with("postgres") {
                "postgres"
            } else if url.starts_with("mysql") || url.starts_with("mariadb") {
                "mysql"
            } else {
                "sqlite"
            };

            builder.with_envs([("DB_CONNECTION", driver), ("DATABASE_URL", url.as_str())])
        }
        _ => builder.with_envs([("DB_CONNECTION", "sqlite"), ("DATABASE_URL", "sqlite::memory:")]),
    }
}

/// Create a fresh application for one test.
pub fn create() -> Application {
    configure().create()
}
