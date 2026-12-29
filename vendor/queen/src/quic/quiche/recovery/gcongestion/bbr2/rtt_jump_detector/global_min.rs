use std::time::Duration;
use std::time::Instant;

use super::RttJumpUpdate;




























#[derive(Debug, Default, Clone, Copy)]
enum GlobalMinEpisode {

    #[default]
    Idle,


    Active {
        elevated_samples: usize,
        episode_start_time: Instant,
    },

    Persistent,
}



const GLOBAL_MIN_JUMP_THRESHOLD: f32 = 3.0;


const GLOBAL_MIN_CONFIRM_SAMPLES: usize = 3;



const GLOBAL_MIN_CONFIRM_DURATION_MULTIPLIER: u32 = 3;

#[derive(Debug, Default)]
pub(super) struct GlobalMinDetector {

    baseline: Option<Duration>,


    episode: GlobalMinEpisode,
}

impl GlobalMinDetector {



    pub(super) fn on_rtt_sample(
        &mut self, rtt_sample: Duration, event_time: Instant,
        full_bandwidth_reached: bool,
    ) -> RttJumpUpdate {
        if !full_bandwidth_reached {
            self.update_baseline(rtt_sample);
            return RttJumpUpdate::None;
        }

        let Some(baseline) = self.baseline else {
            self.update_baseline(rtt_sample);
            return RttJumpUpdate::None;
        };

        let is_jump = rtt_sample > baseline.mul_f32(GLOBAL_MIN_JUMP_THRESHOLD);
        let is_clear = !is_jump;
        let mut update = RttJumpUpdate::None;

        match self.episode {
            GlobalMinEpisode::Idle =>
                if is_jump {
                    self.episode = GlobalMinEpisode::Active {
                        elevated_samples: 1,
                        episode_start_time: event_time,
                    };
                },

            GlobalMinEpisode::Active {
                elevated_samples,
                episode_start_time,
            } =>
                if is_clear {
                    self.episode = GlobalMinEpisode::Idle;
                } else {
                    let elevated_samples = elevated_samples + 1;
                    let dwell = baseline * GLOBAL_MIN_CONFIRM_DURATION_MULTIPLIER;
                    let samples_ok =
                        elevated_samples >= GLOBAL_MIN_CONFIRM_SAMPLES;
                    let time_ok = event_time
                        .saturating_duration_since(episode_start_time) >=
                        dwell;

                    if samples_ok && time_ok {
                        update = RttJumpUpdate::PersistentConfirmed {
                            episode_start_time,
                        };
                        self.episode = GlobalMinEpisode::Persistent;
                    } else {
                        self.episode = GlobalMinEpisode::Active {
                            elevated_samples,
                            episode_start_time,
                        };
                    }
                },

            GlobalMinEpisode::Persistent =>
                if is_clear {
                    self.episode = GlobalMinEpisode::Idle;
                },
        }

        self.update_baseline(rtt_sample);
        update
    }

    fn update_baseline(&mut self, rtt_sample: Duration) {
        self.baseline =
            Some(self.baseline.map_or(rtt_sample, |min| min.min(rtt_sample)));
    }

    #[cfg(test)]
    pub(super) fn is_rtt_jump_active(&self) -> bool {
        !matches!(self.episode, GlobalMinEpisode::Idle)
    }

    #[cfg(test)]
    pub(super) fn is_rtt_jump_persistent(&self) -> bool {
        matches!(self.episode, GlobalMinEpisode::Persistent)
    }
}

#[cfg(test)]
#[path = "global_min_tests.rs"]
mod tests;
