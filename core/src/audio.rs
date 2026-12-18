use symphonia::core::codecs::DecoderOptions;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::{MediaSourceStream, MediaSourceStreamOptions};
use symphonia::core::probe::Hint;
use symphonia::core::errors::Error as SymphoniaError;
use std::fs::File;
use std::path::Path;

pub struct AudioDecoder;

impl AudioDecoder {
    pub fn decode(path: &Path) -> Result<(), SymphoniaError> {
        let file = File::open(path)?;

        let mss = MediaSourceStream::new(Box::new(file), MediaSourceStreamOptions::default());

        let format_opts = FormatOptions::default();
        let decoder_opts = DecoderOptions::default();

        let hint = Hint::new();

        let probed = symphonia::default::get_probe()
            .format(&hint, mss, &format_opts, &Default::default())?;

        let mut format = probed.format;
        let track = format.default_track().ok_or(SymphoniaError::Unsupported("No default track found"))?;

        let mut decoder = symphonia::default::get_codecs().make(&track.codec_params, &decoder_opts)?;

        while let Ok(packet) = format.next_packet() {
            let decoded = decoder.decode(&packet)?;
            println!("Decoded buffer length: {}", decoded.frames());
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_decode_audio() {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("resources/test.mp3"); 

        let result = AudioDecoder::decode(&path);
        assert!(result.is_ok(), "Failed to decode audio file");
    }
}