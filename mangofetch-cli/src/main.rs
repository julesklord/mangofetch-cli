use anyhow::Result;
use clap::Parser;
use mangofetch_cli_common::{
    build_theme, dispatch_command, mangofetch_core,
    reporter::{CLIReporter, CliTheme},
    AppMeta, Commands,
};
use mangofetch_core::core::manager::queue::DownloadQueue;
use mangofetch_core::core::manager::recovery;
use mangofetch_core::core::registry::PlatformRegistry;
use mangofetch_core::core::traits::DownloadReporter;
use std::sync::Arc;

const APP_META: AppMeta = AppMeta {
    version: env!("CARGO_PKG_VERSION"),
    author: "TropicalDev",
    repository: "https://github.com/julesklord/mangofetch-cli",
};

#[derive(Parser)]
#[command(name = "mangofetch")]
#[command(about = "MangoFetch Command Line Interface", long_about = None)]
#[command(version = env!("CARGO_PKG_VERSION"))]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Theme: 'brutalist' (default), 'zen', or 'auto'
    #[arg(long, default_value = "auto")]
    theme: String,

    /// Force ASCII-only output (no Unicode)
    #[arg(long)]
    ascii_only: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    mangofetch_core::core::logger::init_logging_ext(cli.verbose, true);
    recovery::init_from_disk();

    let theme: Arc<dyn CliTheme> = build_theme(&cli.theme, cli.ascii_only);
    let reporter: Option<Arc<dyn DownloadReporter>> =
        Some(Arc::new(CLIReporter::with_theme(theme.clone())));

    let registry = Arc::new(PlatformRegistry::with_default_platforms());

    let mut q_obj = DownloadQueue::new(3, reporter.clone());
    q_obj.load_from_recovery(&registry);
    let queue = Arc::new(tokio::sync::Mutex::new(q_obj));

    dispatch_command(cli.command, &registry, &queue, reporter, &theme, &APP_META).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use mangofetch_cli_common::AboutTopic;

    #[test]
    fn cli_parses_download_audio_only() {
        let cli = Cli::try_parse_from([
            "mangofetch",
            "download",
            "https://www.youtube.com/watch?v=aqz-KE-bpKQ",
            "--yes",
            "--audio-only",
        ])
        .expect("should parse download --audio-only");

        match cli.command {
            Commands::Download {
                url,
                audio_only,
                yes,
                ..
            } => {
                assert_eq!(url, "https://www.youtube.com/watch?v=aqz-KE-bpKQ");
                assert!(audio_only);
                assert!(yes);
            }
            other => panic!("unexpected command: {:?}", other),
        }
    }

    #[test]
    fn cli_parses_info_clean_and_about_roadmap() {
        let info_cli = Cli::try_parse_from(["mangofetch", "info", "https://example.com/v"])
            .expect("should parse info");
        assert!(matches!(info_cli.command, Commands::Info { .. }));

        let clean_cli =
            Cli::try_parse_from(["mangofetch", "clean", "--logs"]).expect("should parse clean");
        assert!(matches!(
            clean_cli.command,
            Commands::Clean {
                finished: false,
                failed: false,
                logs: true
            }
        ));

        let about_cli = Cli::try_parse_from(["mangofetch", "--theme", "zen", "about", "roadmap"])
            .expect("should parse about roadmap");
        assert_eq!(about_cli.theme, "zen");
        assert!(matches!(
            about_cli.command,
            Commands::About {
                topic: Some(AboutTopic::Roadmap)
            }
        ));
    }

    #[test]
    fn cli_requires_subcommand() {
        assert!(Cli::try_parse_from(["mangofetch"]).is_err());
    }
}
