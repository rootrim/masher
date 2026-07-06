use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Songs to play simultaniously
    #[arg(value_name = "FILES")]
    songs: Vec<PathBuf>,

    /// Optional output file (WIP)
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,
}

fn main() {
    let cli = Cli::parse();

    println!("songs: {:?}", cli.songs);

    if let Some(out) = cli.output {
        println!("output: {:?}", out);
    }
}
