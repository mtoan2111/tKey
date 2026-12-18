// SPDX-License-Identifier: GPL-2.0-or-later
// The short beep that tells which mode was chosen, as a WAV held in memory:
// a high one for Vietnamese and a low one for English, like the classic
// keyboard switch beep. Windows only; macOS keeps its own chime.

const RATE: u32 = 22050;

pub fn beep(vietnamese: bool) -> Vec<u8> {
    let (hz, ms) = if vietnamese { (1175.0, 90) } else { (660.0, 90) };
    let frames = RATE * ms / 1000;
    let fade = RATE / 400; // 2.5 ms, so the ends do not click
    let mut data = b"RIFF".to_vec();
    data.extend((36 + frames * 2).to_le_bytes());
    data.extend(b"WAVEfmt ");
    // PCM, mono, 16 bit.
    for v in [16u32, 0x10001, RATE, RATE * 2, 0x100002] {
        data.extend(v.to_le_bytes());
    }
    data.extend(b"data");
    data.extend((frames * 2).to_le_bytes());
    for i in 0..frames {
        let t = i as f32 / RATE as f32;
        // A square wave with soft corners sounds like a small speaker's beep.
        let wave = ((2.0 * std::f32::consts::PI * hz * t).sin() * 4.0).clamp(-1.0, 1.0);
        let edge = (i.min(frames - 1 - i) as f32 / fade as f32).min(1.0);
        data.extend(((wave * edge * 7000.0) as i16).to_le_bytes());
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valid_short_wave_with_quiet_ends() {
        for vietnamese in [false, true] {
            let wav = beep(vietnamese);
            assert_eq!(&wav[..4], b"RIFF");
            assert_eq!(&wav[8..16], b"WAVEfmt ");
            let size = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
            assert_eq!(wav.len(), 44 + size);
            let samples: Vec<i16> = wav[44..]
                .chunks(2)
                .map(|b| i16::from_le_bytes([b[0], b[1]]))
                .collect();
            assert!(samples.len() < RATE as usize / 5);
            assert_eq!(samples[0], 0);
            assert!(samples.iter().any(|&s| s.abs() > 6000));
        }
        assert_ne!(beep(true), beep(false));
    }
}
