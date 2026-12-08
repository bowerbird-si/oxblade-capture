//! The directive pair inside a Laravel for Rust application, registered by its provider.
#![cfg(feature = "laravel")]

use laravel::{Application, view::view};
use oxblade_capture::laravel::CaptureServiceProvider;
use oxblade_laravel::{BladeEngine, BladeServiceProvider};

#[tokio::test]
async fn the_provider_registers_the_directive_pair() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let views = root.path().join("resources/views");
    std::fs::create_dir_all(&views)?;
    std::fs::write(
        views.join("page.blade.html"),
        concat!(
            "@capture(hello, name, greeting = 'Hello')\n",
            "    {{ greeting }}, {{ name }}!\n",
            "@endcapture\n",
            "{{ hello('world') }}\n",
        ),
    )?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(CaptureServiceProvider);
        })
        .create();
    app.boot().await.map_err(|error| error.to_string())?;
    let html = app
        .scope(async || view("page", ()).render().map(|value| value.into_string()))
        .await
        .map_err(|error| error.to_string())?;
    assert_eq!(html, "Hello, world!\n\n            \n");
    Ok(())
}
