//! Local Whisper inference via whisper-rs (whisper.cpp bindings). Phase 1 uses
//! a record-then-transcribe model: one `full()` pass over the buffered
//! utterance. The context is loaded once and kept resident in AppState.

use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

/// Load a Whisper context from a GGML/GGUF model file.
pub fn load_context(model_path: &str) -> anyhow::Result<WhisperContext> {
    WhisperContext::new_with_params(model_path, WhisperContextParameters::default())
        .map_err(|e| anyhow::anyhow!("failed to load whisper model '{model_path}': {e:?}"))
}

/// Transcribe 16 kHz mono f32 samples to text.
pub fn transcribe(ctx: &WhisperContext, samples: &[f32], language: &str) -> anyhow::Result<String> {
    let mut state = ctx
        .create_state()
        .map_err(|e| anyhow::anyhow!("whisper state: {e:?}"))?;

    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_language(if language == "auto" {
        None
    } else {
        Some(language)
    });
    params.set_print_special(false);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    let threads = std::thread::available_parallelism()
        .map(|n| n.get() as i32)
        .unwrap_or(4);
    params.set_n_threads(threads);

    state
        .full(params, samples)
        .map_err(|e| anyhow::anyhow!("whisper inference: {e:?}"))?;

    let n = state
        .full_n_segments()
        .map_err(|e| anyhow::anyhow!("whisper segments: {e:?}"))?;
    let mut text = String::new();
    for i in 0..n {
        text.push_str(
            &state
                .full_get_segment_text(i)
                .map_err(|e| anyhow::anyhow!("whisper segment text: {e:?}"))?,
        );
    }
    Ok(text.trim().to_string())
}
