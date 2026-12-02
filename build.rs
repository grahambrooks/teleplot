//! rust-embed only tracks files that existed when the server last compiled.
//! Watching the site directory makes a rebuilt client bundle force the server
//! to re-embed it. The WASM build skips this: it writes that directory itself.
//!
//! The site directory is `target/site`, unless `TELEPLOT_SITE_DIR` names
//! another. A program that depends on teleplot (habit embeds it) compiles it
//! from cargo's git checkout, which has no `target/site`: it builds the client
//! from the same revision and points `TELEPLOT_SITE_DIR` at the result.
//! The embed is written to `$OUT_DIR/site.rs` with the resolved, absolute
//! path, and `server/assets.rs` includes it. (rust-embed's own
//! `interpolate-folder-path` would pull in an MPL-licensed crate.)

use std::path::PathBuf;

fn main() {
    if std::env::var_os("CARGO_FEATURE_SSR").is_some() {
        println!("cargo:rerun-if-env-changed=TELEPLOT_SITE_DIR");
        let site = match std::env::var_os("TELEPLOT_SITE_DIR") {
            Some(dir) => PathBuf::from(dir),
            None => PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("set by cargo"))
                .join("target/site"),
        };
        println!("cargo:rerun-if-changed={}", site.display());
        let embed = format!(
            "#[derive(RustEmbed)]\n#[folder = {:?}]\n#[allow_missing = true]\nstruct Site;\n",
            format!("{}/", site.display())
        );
        let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("set by cargo")).join("site.rs");
        std::fs::write(out, embed).expect("write site.rs");
    } else {
        println!("cargo:rerun-if-changed=build.rs");
    }
}
