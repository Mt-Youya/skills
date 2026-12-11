//! Top-level CLI runner handling argument parsing, JSON envelopes, and exit codes.

use crate::cli::args::Cli;
use crate::cli::dispatch;

/// Parses arguments, executes the requested command, emits output, and returns the exit code.
#[must_use]
pub fn run() -> i32 {
    use clap::Parser;

    let cli = match Cli::try_parse() {
        Ok(parsed) => parsed,
        Err(err) => {
            let code = err.exit_code();
            let _ = err.print();
            return code;
        }
    };

    let json_mode = cli.json;
    match dispatch::dispatch(cli) {
        Ok(outcome) => {
            if json_mode {
                let envelope = if outcome.exit_code == 0 {
                    serde_json::json!({
                        "ok": true,
                        "data": outcome.json_data,
                    })
                } else {
                    serde_json::json!({
                        "ok": false,
                        "error": {
                            "code": outcome.exit_code,
                            "message": outcome.error_message.unwrap_or_else(|| "check failed".to_string()),
                        },
                        "data": outcome.json_data,
                    })
                };
                println!("{envelope}");
            } else {
                print!("{}", outcome.text_output);
            }
            outcome.exit_code
        }
        Err(err) => {
            if json_mode {
                let envelope = serde_json::json!({
                    "ok": false,
                    "error": {
                        "code": 1,
                        "message": format!("{err:#}"),
                    }
                });
                println!("{envelope}");
            } else {
                eprintln!("error: {err:#}");
            }
            1
        }
    }
}
