//! Compile-time plumbing for Supabase credentials.
//!
//! A WASM bundle has no process environment, so `SUPABASE_URL` / `SUPABASE_ANON_KEY`
//! are baked in at compile time via `option_env!` (see `src/supabase.rs`).
//! These directives force a rebuild whenever those values change, otherwise cargo
//! would happily reuse a bundle carrying stale credentials.

fn main() {
    println!("cargo:rerun-if-env-changed=SUPABASE_URL");
    println!("cargo:rerun-if-env-changed=SUPABASE_ANON_KEY");
    println!("cargo:rerun-if-env-changed=SUPABASE_TABLE");
}
