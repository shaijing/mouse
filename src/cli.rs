use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Reverse mouse scrolling on macOS")]
pub struct Args {
    /// Read this TOML file instead of MOUSE_CONFIG or the XDG file
    #[arg(long, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// Validate configuration and exit without accessing mouse events
    #[arg(long)]
    pub check_config: bool,
}
