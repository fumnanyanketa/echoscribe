//! Microphone capture via cpal. Audio is captured natively (not in the
//! webview) so it works reliably across platforms — including Linux, where
//! WebKitGTK `getUserMedia` is unreliable — and gives us raw PCM for Whisper.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SizedSample};
use tauri::{AppHandle, Emitter};

/// Whisper expects 16 kHz mono f32 PCM.
pub const TARGET_RATE: u32 = 16_000;

/// Spawn a thread that captures from the default input device until
/// `recording` is cleared. Accumulates mono samples into `samples` (at the
/// device's native rate) and emits `audio:level` RMS events for the waveform.
pub fn start_capture(
    app: AppHandle,
    samples: Arc<Mutex<Vec<f32>>>,
    input_rate: Arc<AtomicU32>,
    recording: Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        if let Err(e) = run(app, samples, input_rate, recording) {
            eprintln!("[audio] capture error: {e:#}");
        }
    });
}

fn run(
    app: AppHandle,
    samples: Arc<Mutex<Vec<f32>>>,
    input_rate: Arc<AtomicU32>,
    recording: Arc<AtomicBool>,
) -> anyhow::Result<()> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or_else(|| anyhow::anyhow!("no input device available"))?;
    let supported = device.default_input_config()?;
    let sample_format = supported.sample_format();
    input_rate.store(supported.sample_rate().0, Ordering::Relaxed);
    let channels = supported.channels() as usize;
    let config: cpal::StreamConfig = supported.into();

    let stream = match sample_format {
        cpal::SampleFormat::F32 => build::<f32>(&device, &config, channels, app, samples)?,
        cpal::SampleFormat::I16 => build::<i16>(&device, &config, channels, app, samples)?,
        cpal::SampleFormat::U16 => build::<u16>(&device, &config, channels, app, samples)?,
        other => return Err(anyhow::anyhow!("unsupported sample format: {other:?}")),
    };

    stream.play()?;
    while recording.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(40));
    }
    drop(stream);
    Ok(())
}

fn build<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    channels: usize,
    app: AppHandle,
    samples: Arc<Mutex<Vec<f32>>>,
) -> anyhow::Result<cpal::Stream>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let err_fn = |e| eprintln!("[audio] stream error: {e}");
    let stream = device.build_input_stream(
        config,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            let mut frame_samples = Vec::with_capacity(data.len() / channels + 1);
            let mut sum_sq = 0.0f32;
            for frame in data.chunks(channels) {
                let mut acc = 0.0f32;
                for &s in frame {
                    acc += f32::from_sample(s);
                }
                let mono = acc / channels.max(1) as f32;
                sum_sq += mono * mono;
                frame_samples.push(mono);
            }
            if let Ok(mut buf) = samples.lock() {
                buf.extend_from_slice(&frame_samples);
            }
            let rms = (sum_sq / frame_samples.len().max(1) as f32).sqrt();
            let _ = app.emit("audio:level", rms);
        },
        err_fn,
        None,
    )?;
    Ok(stream)
}

/// Resample mono f32 to 16 kHz with linear interpolation. Good enough for
/// speech; avoids pulling in a heavier resampler dependency. Pure function so
/// it can be unit-tested.
pub fn resample_to_16k(input: &[f32], in_rate: u32) -> Vec<f32> {
    if input.is_empty() || in_rate == 0 || in_rate == TARGET_RATE {
        return input.to_vec();
    }
    let ratio = TARGET_RATE as f64 / in_rate as f64;
    let out_len = ((input.len() as f64) * ratio).round() as usize;
    let mut out = Vec::with_capacity(out_len);
    let last = input.len() - 1;
    for i in 0..out_len {
        let src = i as f64 / ratio;
        let idx = src.floor() as usize;
        let frac = (src - idx as f64) as f32;
        let a = input[idx.min(last)];
        let b = input[(idx + 1).min(last)];
        out.push(a + (b - a) * frac);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passthrough_when_already_16k() {
        let input = vec![0.1, 0.2, 0.3];
        assert_eq!(resample_to_16k(&input, TARGET_RATE), input);
    }

    #[test]
    fn empty_input_returns_empty() {
        assert!(resample_to_16k(&[], 48_000).is_empty());
    }

    #[test]
    fn downsample_48k_halves_length_to_16k_third() {
        // 48k -> 16k is a 1/3 ratio.
        let input: Vec<f32> = (0..300).map(|i| i as f32).collect();
        let out = resample_to_16k(&input, 48_000);
        assert_eq!(out.len(), 100);
        // First sample preserved.
        assert!((out[0] - 0.0).abs() < 1e-6);
    }
}
