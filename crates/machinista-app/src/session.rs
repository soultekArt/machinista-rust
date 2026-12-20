//! Shared project playback session: load/compile/preload for `play` and `run` (tickets 0156/0157).

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use hound::{SampleFormat, WavSpec, WavWriter};
use machinista_audio::{
    AudioCommand, AudioError, AudioSettings, Renderer, RunningStream, Sampler, StreamHost,
    StreamStats,
};
use machinista_core::{ProjectDocument, ProjectError};
use machinista_seq::{SeqError, SequencePlan, TransportMode, compile};
use thiserror::Error;

/// A loaded project ready for playback.
pub struct PlaybackSession {
    /// Parsed project.
    pub project: ProjectDocument,
    /// The project file path.
    pub path: PathBuf,
    /// Preloaded sampler.
    pub sampler: Arc<Sampler>,
    /// Compiled immutable sequence plan.
    pub plan: Arc<SequencePlan>,
    /// Missing/invalid sample warnings (playback continues).
    pub warnings: Vec<String>,
    /// The project was restored from an autosave checkpoint.
    pub recovered: bool,
    /// No saved project existed, so a new empty project was created in memory.
    pub new_project: bool,
}

/// Why a playback session could not be prepared.
#[derive(Debug, Error)]
pub enum SessionError {
    /// Project load/validation failure.
    #[error("{0}")]
    Project(#[from] ProjectError),
    /// Sequence compilation failure.
    #[error("{0}")]
    Sequence(SeqError),
    /// Audio host failure.
    #[error("{0}")]
    Audio(#[from] AudioError),
    /// Offline WAV write failure.
    #[error("cannot write {path}: {source}")]
    Wav {
        /// Output path.
        path: PathBuf,
        /// OS error.
        #[source]
        source: std::io::Error,
    },
    /// Offline WAV writer failure.
    #[error("cannot encode {path}: {message}")]
    WavEncode {
        /// Output path.
        path: PathBuf,
        /// Detail.
        message: String,
    },
    /// Controller output write failure (hotplug handling resets the session).
    #[error("controller output failed: {0}")]
    Output(String),
    /// Audio command/plan ring failure.
    #[error("audio control failed: {0}")]
    AudioControl(String),
}

impl From<SeqError> for SessionError {
    fn from(error: SeqError) -> Self {
        SessionError::Sequence(error)
    }
}

/// Parse a CLI mode name.
pub fn parse_mode(name: &str) -> Result<TransportMode, String> {
    match name.trim().to_ascii_lowercase().as_str() {
        "scenes" | "scene" => Ok(TransportMode::Scenes),
        "song" => Ok(TransportMode::Song),
        "clips" | "clip" => Ok(TransportMode::Clips),
        other => Err(format!(
            "unknown mode `{other}`; expected scenes, song or clips"
        )),
    }
}

/// Choose the default mode from the project's arrangement/song.
pub fn default_mode(project: &ProjectDocument) -> TransportMode {
    if project
        .arrangement
        .as_ref()
        .and_then(|arrangement| arrangement.mode.as_deref())
        == Some("CLIPS")
    {
        TransportMode::Clips
    } else if project.song.as_ref().is_some_and(|song| !song.is_empty()) {
        TransportMode::Song
    } else {
        TransportMode::Scenes
    }
}

/// Load a project, compile its sequence and preload all samples.
pub fn load_session(
    path: &Path,
    mode: Option<TransportMode>,
    scene: usize,
    target_rate: u32,
) -> Result<PlaybackSession, SessionError> {
    let loaded = ProjectDocument::load(path)?;
    let (project, recovered) = match crate::controller::persist::recover_project(path, &loaded) {
        Some(candidate) => (candidate, true),
        None => (loaded, false),
    };
    let mode = mode.unwrap_or_else(|| default_mode(&project));
    let plan = Arc::new(compile(&project, mode, scene)?);
    let (sampler, warnings) = Sampler::load_project(&project, path, target_rate);
    Ok(PlaybackSession {
        project,
        path: path.to_path_buf(),
        sampler: Arc::new(sampler),
        plan,
        warnings,
        recovered,
        new_project: false,
    })
}

/// Seconds represented by a plan's timeline when finite.
pub fn plan_seconds(plan: &SequencePlan) -> Option<f64> {
    plan.total_ticks
        .map(|ticks| ticks * 60.0 / (plan.tempo * 96.0))
}

/// Render a session offline (no audio device) with the same sampler/sequencer graph.
pub fn render_offline(
    session: &PlaybackSession,
    settings: &AudioSettings,
    seconds: f64,
    output: &Path,
) -> Result<machinista_audio::StatsSnapshot, SessionError> {
    let rate = settings.sample_rate;
    let frames = (seconds.max(0.0) * f64::from(rate)).round() as usize;
    let stats = Arc::new(StreamStats::default());
    let mut renderer = Renderer::new_with_sampler(
        rate,
        2,
        settings.gain,
        Some(session.sampler.clone()),
        stats.clone(),
    );
    renderer.replace_plan(session.plan.clone());
    renderer.handle(AudioCommand::Restart);
    let spec = WavSpec {
        channels: 2,
        sample_rate: rate,
        bits_per_sample: 32,
        sample_format: SampleFormat::Float,
    };
    let mut writer = WavWriter::create(output, spec).map_err(|error| SessionError::WavEncode {
        path: output.to_path_buf(),
        message: error.to_string(),
    })?;
    let mut block = vec![0.0f32; 256 * 2];
    let mut written = 0usize;
    while written < frames {
        renderer.render(&mut block);
        let take = (frames - written).min(256);
        for sample in &block[..take * 2] {
            writer
                .write_sample(*sample)
                .map_err(|error| SessionError::WavEncode {
                    path: output.to_path_buf(),
                    message: error.to_string(),
                })?;
        }
        written += take;
    }
    writer.finalize().map_err(|error| SessionError::WavEncode {
        path: output.to_path_buf(),
        message: error.to_string(),
    })?;
    Ok(stats.snapshot())
}

/// Statistics snapshot copied from `StreamStats` for callers that only need values.
pub fn snapshot_stats(stats: &StreamStats) -> machinista_audio::StatsSnapshot {
    stats.snapshot()
}

/// Run a session on the configured audio device in real time.
pub fn play_realtime(
    session: &PlaybackSession,
    settings: &AudioSettings,
    seconds: Option<f64>,
    stop: impl Fn() -> bool,
) -> Result<
    (
        machinista_audio::StreamInfo,
        machinista_audio::StatsSnapshot,
        machinista_audio::SeqStatus,
    ),
    SessionError,
> {
    let mut stream: RunningStream =
        StreamHost::start_with_sampler(settings, session.sampler.clone())?;
    let info = stream.info().clone();
    stream.set_plan(session.plan.clone())?;
    stream.send(AudioCommand::Restart)?;
    let start = Instant::now();
    let limit = seconds.map(Duration::from_secs_f64);
    loop {
        stream.maintain();
        if stop() || stream.stats().fatal() || limit.is_some_and(|limit| start.elapsed() >= limit) {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = stream.send(AudioCommand::Stop);
    std::thread::sleep(Duration::from_millis(20));
    stream.maintain();
    Ok((info, stream.stats().snapshot(), stream.seq_status()))
}

/// Flush a file's parent directory and file (used by tests/helpers if needed).
pub fn sync_file(path: &Path) -> std::io::Result<()> {
    let mut file = File::options().write(true).open(path)?;
    file.flush()?;
    file.sync_all()
}
