use clap::Parser;
use rodio::{Decoder, DeviceSinkBuilder, SpatialPlayer};
use std::error::Error;
use std::fs::File;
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

type FileDecoder = rodio::Decoder<std::io::BufReader<std::fs::File>>;

struct GroupedSongs {
    left: Vec<FileDecoder>,
    right: Vec<FileDecoder>,
}

impl GroupedSongs {
    fn build(songs: Vec<PathBuf>) -> Self {
        let mut decodes: Vec<FileDecoder> = songs
            .into_iter()
            .map(|s| {
                let file = File::open(&s).unwrap();
                Decoder::try_from(file).unwrap()
            })
            .collect();

        let half = decodes.len() / 2;
        let right = decodes.split_off(half);

        Self {
            left: decodes,
            right,
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    println!("songs: {:?}", cli.songs);

    if let Some(out) = cli.output {
        println!("output: {:?}", out);
    }

    let sink = DeviceSinkBuilder::open_default_sink().unwrap();
    let mixer = sink.mixer();

    const LEFT_EAR: [f32; 3] = [-100., -100., -100.];
    const RIGHT_EAR: [f32; 3] = [100., 100., 100.];

    let mut players = Vec::with_capacity(cli.songs.len());
    let song_group = GroupedSongs::build(cli.songs);

    for song in song_group.left {
        let player = SpatialPlayer::connect_new(mixer, LEFT_EAR, LEFT_EAR, RIGHT_EAR);
        player.append(song);
        players.push(player);
    }

    for song in song_group.right {
        let player = SpatialPlayer::connect_new(mixer, RIGHT_EAR, LEFT_EAR, RIGHT_EAR);
        player.append(song);
        players.push(player);
    }

    for player in players {
        player.sleep_until_end();
    }

    Ok(())
}
