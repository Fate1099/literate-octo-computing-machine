fn main() {
    // Windows MSVC only: statically link the VC runtime (vcruntime140.dll)
    // so the .exe needs no redistributable DLLs. The UCRT ships with
    // Windows 10+ and stays dynamic (the standard "hybrid CRT" approach).
    // This is a no-op on Linux/macOS.
    #[cfg(all(windows, target_env = "msvc"))]
    static_vcruntime::metabuild();
}
