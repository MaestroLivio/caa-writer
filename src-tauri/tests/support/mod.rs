use std::io::Write;

pub fn report(message: &str) {
    eprintln!("{message}");
    if let Some(path) = std::env::var_os("GITHUB_STEP_SUMMARY") {
        let mut summary = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .expect("apertura riepilogo CI");
        writeln!(summary, "- {message}").expect("scrittura riepilogo CI");
    }
}
