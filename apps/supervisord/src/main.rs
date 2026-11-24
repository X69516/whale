mod bootstrap;
mod shutdown;

use std::process::ExitCode;

use whale_config::WhaleConfig;

#[tokio::main]
async fn main() -> ExitCode {
    let config = match WhaleConfig::from_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("supervisord: invalid configuration: {error}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(error) = whale_logging::init(&config.logging) {
        eprintln!("supervisord: logging initialization failed: {error}");
        return ExitCode::FAILURE;
    }

    match bootstrap::run(config).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(
                error = %error,
                "Supervisor startup or runtime failed"
            );

            ExitCode::FAILURE
        }
    }
}
