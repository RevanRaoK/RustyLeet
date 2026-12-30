#[allow(dead_code)]
mod keymap;
#[allow(dead_code)]
mod state;
#[allow(dead_code)]
mod theme;

const STARTUP_ERROR: &str = "RustyLeet app is not wired yet: the GPUI shell has not been built. \
     Run `cargo check --workspace` to verify crates; the app binary arrives in a later task.";

fn main() {
    eprintln!("{STARTUP_ERROR}");
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    #[test]
    fn stub_reports_actionable_error() {
        let message = super::STARTUP_ERROR;
        assert!(message.contains("not wired yet"));
        assert!(message.contains("cargo check --workspace"));
    }
}
