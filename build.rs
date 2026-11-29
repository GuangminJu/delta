fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    // The MSVC linker reserves 1 MiB for the main thread's stack, where Linux and macOS give it
    // 8 MiB. Without optimization, the code clap derives to build delta's options takes about
    // 0.9 MiB of stack in a single frame, so a debug build overflows the stack on startup.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        println!("cargo:rustc-link-arg-bins=/STACK:{}", 8 * 1024 * 1024);
    }
}
