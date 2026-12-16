//! Decodes a local audio file without opening an output device.
//!
//! ```sh
//! cargo run -p rustsound-audio --example decode -- path/to/file.m4a
//! ```

use std::{fs::File, io::BufReader};

use rodio::{Decoder, Source};

fn main() {
    let path = std::env::args().nth(1).expect("uso: decode <arquivo>");
    let file = File::open(&path).expect("abrir arquivo");
    let decoder = Decoder::try_from(BufReader::new(file)).expect("formato não suportado");
    let sample_rate = decoder.sample_rate();
    let channels = decoder.channels();
    let duration = decoder.total_duration();
    let samples = decoder.count();
    println!(
        "ok: {sample_rate} Hz, {channels} canal(is), {samples} amostras, duração {:?}",
        duration
    );
}
