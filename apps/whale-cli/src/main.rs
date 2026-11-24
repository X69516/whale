use std::process::ExitCode;

use whale_config::WhaleConfig;
use whale_sandbox::{ProcessIsolationStatus, SandboxProfile, verify_isolation};

fn print_help() {
    println!(
        "Whale - Security-oriented HTTP server\n\
         \n\
         USAGE:\n\
         \twhale-cli [COMMAND | OPTIONS]\n\
         \n\
         COMMANDS:\n\
         \tcheck-config     Validate runtime configuration from environment\n\
         \tcheck-sandbox    Inspect process sandbox isolation flags\n\
         \n\
         OPTIONS:\n\
         \t-h, --help       Print help\n\
         \t-V, --version    Print version"
    );
}

fn run_args<'a>(mut args: impl Iterator<Item = &'a str>) -> ExitCode {
    match args.next() {
        Some("--version") | Some("-V") => {
            println!("whale {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }

        Some("--help") | Some("-h") | None => {
            print_help();
            ExitCode::SUCCESS
        }

        Some("check-config") => match WhaleConfig::from_env() {
            Ok(config) => {
                println!(
                    "config ok: listen_addr={}, max_connections={}, max_workers={}, log_level={}",
                    config.server.listen_addr,
                    config.server.max_connections,
                    config.supervisor.max_workers,
                    config.logging.level,
                );
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("invalid configuration: {error}");
                ExitCode::FAILURE
            }
        },

        Some("check-sandbox") => {
            #[cfg(target_os = "linux")]
            {
                let profile = SandboxProfile::default();
                match ProcessIsolationStatus::read_current() {
                    Ok(status) => {
                        let report = verify_isolation(&profile, &status);
                        println!(
                            "sandbox status: compliant={}, no_new_privs={}, seccomp_mode={}, cap_eff={}, violations={:?}",
                            report.compliant,
                            status.no_new_privs,
                            status.seccomp_mode,
                            status.cap_eff,
                            report.violations
                        );
                        ExitCode::SUCCESS
                    }
                    Err(error) => {
                        eprintln!("failed to read sandbox status: {error}");
                        ExitCode::FAILURE
                    }
                }
            }
            #[cfg(not(target_os = "linux"))]
            {
                let _ = (
                    ProcessIsolationStatus::parse_proc_status,
                    SandboxProfile::default,
                    verify_isolation,
                );
                println!("sandbox status inspection requires Linux /proc/self/status");
                ExitCode::SUCCESS
            }
        }

        Some(command) => {
            eprintln!("Unknown argument: {command}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run_args(args.iter().map(String::as_str))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_and_version_succeed() {
        assert_eq!(run_args(["--help"].into_iter()), ExitCode::SUCCESS);
        assert_eq!(run_args(["--version"].into_iter()), ExitCode::SUCCESS);
    }

    #[test]
    fn check_config_and_check_sandbox_succeed() {
        assert_eq!(run_args(["check-config"].into_iter()), ExitCode::SUCCESS);
        assert_eq!(run_args(["check-sandbox"].into_iter()), ExitCode::SUCCESS);
    }

    #[test]
    fn unknown_command_fails() {
        assert_eq!(run_args(["invalid-cmd"].into_iter()), ExitCode::FAILURE);
    }
}
