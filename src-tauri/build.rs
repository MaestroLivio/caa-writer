fn main() {
    // Le risorse Android viaggiano come asset dell'APK: le copia Gradle in
    // `assets/caa-resources/` (vedi `scripts/android_signing.py`). Prima erano
    // incorporate nella libreria nativa con `include_bytes!`, quindi duplicate
    // per ognuna delle quattro ABI e l'APK universale superava i 600 MB.
    println!("cargo:rerun-if-changed=../resources/library/manifest.json");
    tauri_build::build()
}
