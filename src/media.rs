//! L7, audio and media foundation.
//! Supports WAV metadata/PCM decoding and Linux audio playback through aplay.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioClip {
    pub path: PathBuf,
    pub channels: u16,
    pub sample_rate: u32,
    pub bits_per_sample: u16,
    pub data_bytes: u32,
}

impl AudioClip {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref().to_path_buf();
        let bytes = fs::read(&path).map_err(|e| format!("Could not read audio '{}': {}", path.display(), e))?;
        parse_wav_header(&path, &bytes)
    }

    pub fn duration_seconds(&self) -> f64 {
        let bytes_per_sample = (self.bits_per_sample / 8) as u64;
        let frame_bytes = bytes_per_sample * self.channels as u64;
        if frame_bytes == 0 || self.sample_rate == 0 { return 0.0; }
        self.data_bytes as f64 / frame_bytes as f64 / self.sample_rate as f64
    }
}

#[derive(Debug, Default)]
pub struct AudioEngine {
    active: Option<Child>,
}

impl AudioEngine {
    pub fn new() -> Self { Self::default() }

    pub fn play_wav(&mut self, path: impl AsRef<Path>) -> Result<(), String> {
        let clip = AudioClip::load(&path)?;
        if clip.channels == 0 || clip.sample_rate == 0 {
            return Err("Audio file has invalid format metadata.".into());
        }
        self.stop();
        let child = Command::new("aplay")
            .arg(path.as_ref())
            .spawn()
            .map_err(|e| format!("Could not start Linux audio player 'aplay': {}", e))?;
        self.active = Some(child);
        Ok(())
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.active.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    pub fn is_playing(&mut self) -> bool {
        if let Some(child) = &mut self.active {
            match child.try_wait() {
                Ok(None) => true,
                _ => { self.active = None; false }
            }
        } else { false }
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) { self.stop(); }
}

fn parse_wav_header(path: &Path, bytes: &[u8]) -> Result<AudioClip, String> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(format!("'{}' is not a RIFF/WAVE file.", path.display()));
    }

    let mut offset = 12usize;
    let mut channels = None;
    let mut sample_rate = None;
    let mut bits = None;
    let mut data_bytes = None;

    while offset + 8 <= bytes.len() {
        let id = &bytes[offset..offset + 4];
        let size = u32::from_le_bytes(bytes[offset + 4..offset + 8].try_into().unwrap()) as usize;
        let start = offset + 8;
        let end = start.saturating_add(size).min(bytes.len());

        if id == b"fmt " && end >= start + 16 {
            let audio_format = u16::from_le_bytes(bytes[start..start + 2].try_into().unwrap());
            if audio_format != 1 { return Err("Only PCM WAV audio is supported.".into()); }
            channels = Some(u16::from_le_bytes(bytes[start + 2..start + 4].try_into().unwrap()));
            sample_rate = Some(u32::from_le_bytes(bytes[start + 4..start + 8].try_into().unwrap()));
            bits = Some(u16::from_le_bytes(bytes[start + 14..start + 16].try_into().unwrap()));
        } else if id == b"data" {
            data_bytes = Some(size as u32);
        }

        offset = start + size + (size % 2);
    }

    Ok(AudioClip {
        path: path.to_path_buf(),
        channels: channels.ok_or("WAV file has no fmt chunk")?,
        sample_rate: sample_rate.ok_or("WAV file has no sample rate")?,
        bits_per_sample: bits.ok_or("WAV file has no bit depth")?,
        data_bytes: data_bytes.ok_or("WAV file has no data chunk")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn parses_pcm_wav_metadata() {
        let path = std::env::temp_dir().join(format!("saral-test-{}.wav", std::process::id()));
        let mut f = fs::File::create(&path).unwrap();
        let data_size = 800u32;
        let riff_size = 36 + data_size;
        f.write_all(b"RIFF").unwrap();
        f.write_all(&riff_size.to_le_bytes()).unwrap();
        f.write_all(b"WAVEfmt ").unwrap();
        f.write_all(&16u32.to_le_bytes()).unwrap();
        f.write_all(&1u16.to_le_bytes()).unwrap();
        f.write_all(&1u16.to_le_bytes()).unwrap();
        f.write_all(&8000u32.to_le_bytes()).unwrap();
        f.write_all(&16000u32.to_le_bytes()).unwrap();
        f.write_all(&2u16.to_le_bytes()).unwrap();
        f.write_all(&16u16.to_le_bytes()).unwrap();
        f.write_all(b"data").unwrap();
        f.write_all(&data_size.to_le_bytes()).unwrap();
        f.write_all(&vec![0u8; data_size as usize]).unwrap();
        drop(f);

        let clip = AudioClip::load(&path).unwrap();
        assert_eq!(clip.channels, 1);
        assert_eq!(clip.sample_rate, 8000);
        assert_eq!(clip.bits_per_sample, 16);
        assert!((clip.duration_seconds() - 0.05).abs() < 0.001);
        let _ = fs::remove_file(path);
    }
}
