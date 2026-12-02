use clap::Parser;
use heaven::cli::{Cli, run};

fn main() -> std::process::ExitCode {
    // `--version --json` pre-parse: genesis prints the envelope and we exit;
    // plain `--version` stays with clap.
    if genesis::cli::maybe_print_version_json("heaven", env!("CARGO_PKG_VERSION")) {
        return std::process::ExitCode::SUCCESS;
    }

    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => std::process::ExitCode::from(code as u8),
        Err(e) => {
            eprintln!("heaven: {e}");
            std::process::ExitCode::from(2)
        }
    }
}
