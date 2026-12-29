use std::time::Duration;
use std::time::Instant;

use super::RttJumpUpdate;














#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HmmState {
    Normal,
    Transient,
    Persistent,
}

impl HmmState {
    fn as_index(self) -> usize {
        match self {
            HmmState::Normal => 0,
            HmmState::Transient => 1,
            HmmState::Persistent => 2,
        }
    }

    fn from_index(index: usize) -> Self {
        match index {
            0 => HmmState::Normal,
            1 => HmmState::Transient,
            2 => HmmState::Persistent,
            _ => unreachable!("invalid HMM state index"),
        }
    }

    fn from_episode(episode: HmmEpisode) -> Self {
        match episode {
            HmmEpisode::Idle => HmmState::Normal,
            HmmEpisode::Active => HmmState::Transient,
            HmmEpisode::Persistent => HmmState::Persistent,
        }
    }

    fn to_episode(self) -> HmmEpisode {
        match self {
            HmmState::Normal => HmmEpisode::Idle,
            HmmState::Transient => HmmEpisode::Active,
            HmmState::Persistent => HmmEpisode::Persistent,
        }
    }

    fn is_more_elevated_than(self, other: Self) -> bool {
        self.as_index() > other.as_index()
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum HmmEpisode {
    #[default]
    Idle,
    Active,
    Persistent,
}

const HMM_STATE_COUNT: usize = 3;
const HMM_BINS: usize = 5;


const HMM_WARMUP_SAMPLES: u32 = 8;


const HMM_MIN_DWELL: Duration = Duration::from_millis(80);



const HMM_TRANSIENT_DWELL_RTTS: u32 = 1;



const HMM_PERSIST_DWELL_RTTS: u32 = 5;



const HMM_CLEAR_DWELL_RTTS: u32 = 1;


const HMM_PERSIST_CONFIRM_SAMPLES: u32 = 3;









const HMM_TRANSITION: [[f32; HMM_STATE_COUNT]; HMM_STATE_COUNT] = [


    [0.9939, 0.0055, 0.0006],

    [0.4500, 0.3500, 0.2000],

    [0.0243, 0.1603, 0.8154],
];



const HMM_EMISSION: [[f32; HMM_BINS]; HMM_STATE_COUNT] = [

    [0.9996, 0.0001, 0.0001, 0.0001, 0.0001],

    [0.1000, 0.3500, 0.3000, 0.1500, 0.1000],

    [0.0001, 0.5000, 0.2200, 0.1600, 0.1199],
];



const HMM_STD_BIN_EDGES: [f32; HMM_BINS - 1] = [1.0, 2.0, 4.0, 8.0];


const HMM_DISP_EWMA_ALPHA: f32 = 0.0625;



const HMM_ELEVATION_FLOOR: f32 = 0.20;


fn hmm_std_bin(elevation: f32, edges: &[f32; HMM_BINS - 1]) -> usize {
    let mut bin = 0;
    while bin < edges.len() && elevation >= edges[bin] {
        bin += 1;
    }
    bin
}


fn hmm_forward_step(
    alpha: &mut [f32; HMM_STATE_COUNT], bin: usize,
    transition: &[[f32; HMM_STATE_COUNT]; HMM_STATE_COUNT],
    emission: &[[f32; HMM_BINS]; HMM_STATE_COUNT],
) {
    let mut next = [0.0f32; HMM_STATE_COUNT];
    for (j, next_j) in next.iter_mut().enumerate() {
        let mut predicted = 0.0f32;
        for (i, &alpha_i) in alpha.iter().enumerate() {
            predicted += alpha_i * transition[i][j];
        }
        *next_j = predicted * emission[j][bin];
    }

    let sum: f32 = next.iter().sum();
    if sum > 0.0 {
        let scale = 1.0 / sum;
        for (dst, src) in alpha.iter_mut().zip(next.iter()) {
            *dst = src * scale;
        }
    } else {
        *alpha = [1.0, 0.0, 0.0];
    }
}


fn hmm_argmax(alpha: &[f32; HMM_STATE_COUNT]) -> HmmState {
    let mut best = 0;
    for state in 1..HMM_STATE_COUNT {
        if alpha[state] > alpha[best] {
            best = state;
        }
    }
    HmmState::from_index(best)
}

fn relative_elevation(rtt_sample: Duration, baseline: Option<Duration>) -> f32 {
    match baseline {
        Some(baseline) if !baseline.is_zero() =>
            (rtt_sample.as_secs_f32() / baseline.as_secs_f32() - 1.0).max(0.0),
        _ => 0.0,
    }
}

fn dwell_for_transition(
    current: HmmState, pending: HmmState, rtt_sample: Duration,
) -> Duration {
    let rtts = if pending.is_more_elevated_than(current) {
        match pending {
            HmmState::Persistent => HMM_PERSIST_DWELL_RTTS,
            HmmState::Transient => HMM_TRANSIENT_DWELL_RTTS,
            HmmState::Normal => unreachable!("normal is not elevated"),
        }
    } else {
        HMM_CLEAR_DWELL_RTTS
    };

    HMM_MIN_DWELL.max(rtt_sample * rtts)
}

#[derive(Debug)]
pub(super) struct HmmDetector {
    episode: HmmEpisode,

    alpha: [f32; HMM_STATE_COUNT],

    valid_samples: u32,

    warmup_contrib: u32,


    dispersion: f32,

    baseline: Option<Duration>,

    pending_state: HmmState,

    pending_start_time: Option<Instant>,

    pending_samples: u32,

    episode_counted: bool,
}

impl Default for HmmDetector {
    fn default() -> Self {
        Self {
            episode: HmmEpisode::Idle,
            alpha: [1.0, 0.0, 0.0],
            valid_samples: 0,
            warmup_contrib: 0,
            dispersion: 0.0,
            baseline: None,
            pending_state: HmmState::Normal,
            pending_start_time: None,
            pending_samples: 0,
            episode_counted: false,
        }
    }
}

impl HmmDetector {


    pub(super) fn on_rtt_sample(
        &mut self, rtt_sample: Duration, event_time: Instant,
        full_bandwidth_reached: bool,
    ) -> RttJumpUpdate {
        self.valid_samples = self.valid_samples.saturating_add(1);

        let rel = relative_elevation(rtt_sample, self.baseline);

        if self.valid_samples <= HMM_WARMUP_SAMPLES {
            if rel > 0.0 {
                self.warmup_contrib = self.warmup_contrib.saturating_add(1);
                self.dispersion +=
                    (rel - self.dispersion) / self.warmup_contrib as f32;
            }
            self.update_baseline(rtt_sample);
            return RttJumpUpdate::None;
        }

        let scale = self.dispersion.max(HMM_ELEVATION_FLOOR);
        let elevation = (rel - self.dispersion).max(0.0) / scale;
        let bin = hmm_std_bin(elevation, &HMM_STD_BIN_EDGES);
        hmm_forward_step(&mut self.alpha, bin, &HMM_TRANSITION, &HMM_EMISSION);

        let raw = hmm_argmax(&self.alpha);

        if !full_bandwidth_reached {
            self.reset_pending(HmmState::Normal);
            self.update_adaptive_state(rtt_sample, false);
            return RttJumpUpdate::None;
        }

        let committed_state = HmmState::from_episode(self.episode);
        let mut committed_to_normal = false;
        let mut update = RttJumpUpdate::None;

        if raw == committed_state {
            self.reset_pending(committed_state);
        } else {
            if raw != self.pending_state || self.pending_start_time.is_none() {
                self.pending_state = raw;
                self.pending_start_time = Some(event_time);
                self.pending_samples = 1;
            } else {
                self.pending_samples = self.pending_samples.saturating_add(1);
            }

            let episode_start = self.pending_start_time.unwrap_or(event_time);
            let dwell = dwell_for_transition(committed_state, raw, rtt_sample);
            let samples_ok = raw != HmmState::Persistent ||
                self.pending_samples >= HMM_PERSIST_CONFIRM_SAMPLES;
            let time_ok =
                event_time.saturating_duration_since(episode_start) >= dwell;

            if samples_ok && time_ok {
                match raw {
                    HmmState::Persistent => {
                        if !self.episode_counted {
                            self.episode_counted = true;
                            update = RttJumpUpdate::PersistentConfirmed {
                                episode_start_time: episode_start,
                            };
                        }
                        self.episode = raw.to_episode();
                    },
                    HmmState::Transient => {
                        self.episode = raw.to_episode();
                    },
                    HmmState::Normal => {
                        committed_to_normal = true;
                        self.episode_counted = false;
                        self.episode = raw.to_episode();
                    },
                }
                self.reset_pending(raw);
            }
        }

        self.update_adaptive_state(rtt_sample, committed_to_normal);
        update
    }

    fn reset_pending(&mut self, state: HmmState) {
        self.pending_state = state;
        self.pending_start_time = None;
        self.pending_samples = 0;
    }

    fn update_adaptive_state(
        &mut self, rtt_sample: Duration, committed_to_normal: bool,
    ) {
        if committed_to_normal {
            self.baseline = Some(rtt_sample);
        } else {
            self.update_baseline(rtt_sample);
        }

        let rel = relative_elevation(rtt_sample, self.baseline);

        if matches!(self.episode, HmmEpisode::Idle) &&
            self.pending_start_time.is_none()
        {
            self.dispersion += HMM_DISP_EWMA_ALPHA * (rel - self.dispersion);
        }
    }

    fn update_baseline(&mut self, rtt_sample: Duration) {
        self.baseline =
            Some(self.baseline.map_or(rtt_sample, |min| min.min(rtt_sample)));
    }

    #[cfg(test)]
    pub(super) fn is_rtt_jump_active(&self) -> bool {
        !matches!(self.episode, HmmEpisode::Idle)
    }

    #[cfg(test)]
    pub(super) fn is_rtt_jump_persistent(&self) -> bool {
        matches!(self.episode, HmmEpisode::Persistent)
    }
}

#[cfg(test)]
#[path = "hmm_tests.rs"]
mod tests;
