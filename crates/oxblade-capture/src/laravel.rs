//! Register the directive pair from a Laravel for Rust service provider.

use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;
use oxblade_laravel::try_register_blade_extensions;

/// Registers `@capture` and `@endcapture` with a Laravel for Rust application.
///
/// PHP equivalent: `BladeCaptureDirectiveServiceProvider`, which Laravel discovers through
/// spatie/laravel-package-tools. Laravel for Rust has no package discovery: add this provider and
/// `oxblade_laravel::BladeServiceProvider` to the application's providers.
///
/// The provider sets no config, as upstream's sets none.
///
/// ```no_run
/// use laravel::Application;
/// use oxblade_capture::laravel::CaptureServiceProvider;
/// use oxblade_laravel::{BladeEngine, BladeServiceProvider};
///
/// # async fn boot() -> Result<(), Box<dyn std::error::Error>> {
/// let app = Application::configure()
///     .with_providers(|providers| {
///         providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
///         providers.add(CaptureServiceProvider);
///     })
///     .create();
/// app.boot().await?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct CaptureServiceProvider;

impl ServiceProvider for CaptureServiceProvider {
    fn config(&self, config: &mut Config, _env: &Env) {
        try_register_blade_extensions(config, |builder, _config| oxblade_capture::extend(builder));
    }
}
