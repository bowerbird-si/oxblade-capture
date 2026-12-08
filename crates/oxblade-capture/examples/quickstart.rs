//! Quick start: the README shows this program, and CI builds and runs it.

use oxblade::engine::Environment;
use oxblade::loader::MemoryLoader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = oxblade_capture::extend(Environment::builder(MemoryLoader::new()))?.build();
    let html = engine.render_str(
        concat!(
            "@capture(hello, name, greeting = 'Hello')\n",
            "    {{ greeting }}, {{ name }}!\n",
            "@endcapture\n",
            "{{ hello('world') }}\n",
        ),
        Default::default(),
    )?;
    assert_eq!(html, "Hello, world!\n\n            \n");
    println!("{}", html.trim_end());
    Ok(())
}
