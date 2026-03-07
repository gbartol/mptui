use std::fs::File;
use std::io::BufReader;
use std::error::Error;

use rodio::{Player, Decoder, MixerDeviceSink, source::Source};


pub struct Audio {
    handle: rodio::MixerDeviceSink,
    player: Player,
}

pub fn init() -> Audio {
    let handle = rodio::DeviceSinkBuilder::open_default_sink()
        .expect("open default audio stream");
    let player = rodio::Player::connect_new(handle.mixer());

    Audio{ handle, player }
}

pub fn play(audio: &mut Audio, file_path: &str ) -> Result<(), Box<dyn Error>> {

    let file = File::open(file_path)?;
    let source = Decoder::try_from(file)?;

    audio.player.append(source);

    Ok(())
}
