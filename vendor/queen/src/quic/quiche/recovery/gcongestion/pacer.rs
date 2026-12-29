use std::time::Instant;

use crate::recovery::gcongestion::bbr2::BBRv2;
use crate::recovery::gcongestion::Bandwidth;
use crate::recovery::gcongestion::CongestionControl;
use crate::recovery::rtt::RttStats;
use crate::recovery::RecoveryStats;
use crate::recovery::ReleaseDecision;
use crate::recovery::ReleaseTime;

use super::Acked;
use super::Lost;



const LUMPY_PACING_CWND_FRACTION: f64 = 0.25;



const LUMPY_PACING_SIZE: usize = 2;



const LUMPY_PACING_MIN_BANDWIDTH_KBPS: Bandwidth =
    Bandwidth::from_kbits_per_second(1_200);



const INITIAL_UNPACED_BURST: usize = 10;

#[derive(Debug)]
pub struct Pacer {

    enabled: bool,

    sender: BBRv2,

    max_pacing_rate: Option<Bandwidth>,

    burst_tokens: usize,

    ideal_next_packet_send_time: ReleaseTime,
    initial_burst_size: usize,


    lumpy_tokens: usize,


    pacing_limited: bool,
}

impl Pacer {



    pub(crate) fn new(
        enabled: bool, congestion: BBRv2, max_pacing_rate: Option<Bandwidth>,
    ) -> Self {
        Pacer {
            enabled,
            sender: congestion,
            max_pacing_rate,
            burst_tokens: INITIAL_UNPACED_BURST,
            ideal_next_packet_send_time: ReleaseTime::Immediate,
            initial_burst_size: INITIAL_UNPACED_BURST,
            lumpy_tokens: 0,
            pacing_limited: false,
        }
    }

    pub fn get_next_release_time(&self) -> ReleaseDecision {
        if !self.enabled {
            return ReleaseDecision {
                time: ReleaseTime::Immediate,
                allow_burst: true,
            };
        }

        let allow_burst = self.burst_tokens > 0 || self.lumpy_tokens > 0;
        ReleaseDecision {
            time: self.ideal_next_packet_send_time,
            allow_burst,
        }
    }

    #[cfg(feature = "qlog")]
    pub fn state_str(&self) -> &'static str {
        self.sender.state_str()
    }

    pub fn get_congestion_window(&self) -> usize {
        self.sender.get_congestion_window()
    }

    pub fn on_packet_sent(
        &mut self, sent_time: Instant, bytes_in_flight: usize,
        packet_number: u64, bytes: usize, is_retransmissible: bool,
        rtt_stats: &RttStats,
    ) {
        self.sender.on_packet_sent(
            sent_time,
            bytes_in_flight,
            packet_number,
            bytes,
            is_retransmissible,
        );

        if !self.enabled || !is_retransmissible {
            return;
        }

        if self.burst_tokens > 0 {
            self.burst_tokens -= 1;
            self.ideal_next_packet_send_time = ReleaseTime::Immediate;
            self.pacing_limited = false;
            return;
        }




        let delay = self
            .pacing_rate(bytes_in_flight + bytes, rtt_stats)
            .transfer_time(bytes as u64);

        if !self.pacing_limited || self.lumpy_tokens == 0 {


            self.lumpy_tokens = 1.max(LUMPY_PACING_SIZE.min(
                (self.sender.get_congestion_window_in_packets() as f64 *
                    LUMPY_PACING_CWND_FRACTION) as usize,
            ));

            if self.sender.bandwidth_estimate(rtt_stats) <
                LUMPY_PACING_MIN_BANDWIDTH_KBPS
            {


                self.lumpy_tokens = 1;
            }

            if bytes_in_flight + bytes >= self.sender.get_congestion_window() {


                self.lumpy_tokens = 1;
            }
        }

        self.lumpy_tokens -= 1;
        self.ideal_next_packet_send_time.set_max(sent_time);
        self.ideal_next_packet_send_time.inc(delay);

        self.pacing_limited = self.sender.can_send(bytes_in_flight + bytes);
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn on_congestion_event(
        &mut self, rtt_updated: bool, prior_in_flight: usize,
        bytes_in_flight: usize, event_time: Instant, acked_packets: &[Acked],
        lost_packets: &[Lost], least_unacked: u64, rtt_stats: &RttStats,
        recovery_stats: &mut RecoveryStats,
    ) {
        self.sender.on_congestion_event(
            rtt_updated,
            prior_in_flight,
            bytes_in_flight,
            event_time,
            acked_packets,
            lost_packets,
            least_unacked,
            rtt_stats,
            recovery_stats,
        );

        if !self.enabled {
            return;
        }

        if lost_packets.iter().any(|lost| lost.bytes_lost > 0) {

            self.burst_tokens = 0;
        } else if prior_in_flight > 0 && bytes_in_flight == 0 {


            self.burst_tokens = self
                .initial_burst_size
                .min(self.sender.get_congestion_window_in_packets());
            self.ideal_next_packet_send_time = ReleaseTime::Immediate;
        }

        if let Some(max_pacing_rate) = self.max_pacing_rate {
            if rtt_updated {
                let max_rate = max_pacing_rate * 1.25f32;
                let max_cwnd =
                    max_rate.to_bytes_per_period(rtt_stats.smoothed_rtt);
                self.sender.limit_cwnd(max_cwnd as usize);
            }
        }
    }

    pub fn on_packet_neutered(&mut self, packet_number: u64) {
        self.sender.on_packet_neutered(packet_number);
    }

    pub fn on_retransmission_timeout(&mut self, packets_retransmitted: bool) {
        self.sender.on_retransmission_timeout(packets_retransmitted)
    }

    pub fn pacing_rate(
        &self, bytes_in_flight: usize, rtt_stats: &RttStats,
    ) -> Bandwidth {
        let sender_rate = self.sender.pacing_rate(bytes_in_flight, rtt_stats);
        match self.max_pacing_rate {
            Some(rate) if self.enabled => rate.min(sender_rate),
            _ => sender_rate,
        }
    }

    pub fn bandwidth_estimate(&self, rtt_stats: &RttStats) -> Bandwidth {
        self.sender.bandwidth_estimate(rtt_stats)
    }

    pub fn max_bandwidth(&self) -> Bandwidth {
        self.sender.max_bandwidth()
    }

    pub fn rtt_persistent_jump_count(&self) -> u64 {
        self.sender.rtt_persistent_jump_count()
    }

    #[cfg(feature = "qlog")]
    pub fn send_rate(&self) -> Option<Bandwidth> {
        self.sender.send_rate()
    }

    #[cfg(feature = "qlog")]
    pub fn ack_rate(&self) -> Option<Bandwidth> {
        self.sender.ack_rate()
    }

    pub fn on_app_limited(&mut self, bytes_in_flight: usize) {
        self.pacing_limited = false;
        self.sender.on_app_limited(bytes_in_flight);
    }

    pub fn update_mss(&mut self, new_mss: usize) {
        self.sender.update_mss(new_mss)
    }

    #[cfg(feature = "qlog")]
    pub fn ssthresh(&self) -> Option<u64> {
        self.sender.ssthresh()
    }

    #[cfg(any(test, feature = "qlog"))]
    pub fn is_app_limited(&self, bytes_in_flight: usize) -> bool {
        !self.is_cwnd_limited(bytes_in_flight)
    }

    #[cfg(any(test, feature = "qlog"))]
    fn is_cwnd_limited(&self, bytes_in_flight: usize) -> bool {
        !self.pacing_limited && self.sender.is_cwnd_limited(bytes_in_flight)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn burst_tokens_refill_when_flight_drains_without_loss() {
        const PACKET_SIZE: usize = 1200;

        let now = Instant::now();
        let initial_rtt = Duration::from_millis(100);
        let rtt_stats = RttStats::new(initial_rtt, Duration::from_millis(25));
        let sender = BBRv2::new(20, 10000, PACKET_SIZE, initial_rtt, None);
        let mut pacer = Pacer::new(true, sender, None);

        let burst = INITIAL_UNPACED_BURST as u64;
        for pkt_num in 0..burst {
            pacer.on_packet_sent(
                now,
                pkt_num as usize * PACKET_SIZE,
                pkt_num,
                PACKET_SIZE,
                true,
                &rtt_stats,
            );
        }
        assert_eq!(pacer.burst_tokens, 0);

        let lost: Vec<Lost> = (0..burst)
            .map(|packet_number| Lost {
                packet_number,
                bytes_lost: PACKET_SIZE,
            })
            .collect();
        pacer.on_congestion_event(
            false,
            INITIAL_UNPACED_BURST * PACKET_SIZE,
            0,
            now,
            &[],
            &lost,
            burst,
            &rtt_stats,
            &mut RecoveryStats::default(),
        );

        pacer.on_congestion_event(
            false,
            0,
            0,
            now,
            &[],
            &[],
            burst,
            &rtt_stats,
            &mut RecoveryStats::default(),
        );
        assert_eq!(pacer.burst_tokens, 0);

        pacer.on_packet_sent(now, 0, burst, PACKET_SIZE, true, &rtt_stats);
        assert_eq!(pacer.burst_tokens, 0);

        pacer.on_congestion_event(
            false,
            2 * PACKET_SIZE,
            PACKET_SIZE,
            now,
            &[],
            &[],
            burst,
            &rtt_stats,
            &mut RecoveryStats::default(),
        );
        assert_eq!(pacer.burst_tokens, 0);

        pacer.on_congestion_event(
            true,
            PACKET_SIZE,
            0,
            now + initial_rtt,
            &[Acked {
                pkt_num: burst,
                time_sent: now,
            }],
            &[Lost {
                packet_number: burst + 1,
                bytes_lost: 0,
            }],
            burst + 2,
            &rtt_stats,
            &mut RecoveryStats::default(),
        );
        assert_eq!(pacer.burst_tokens, INITIAL_UNPACED_BURST);

        pacer.on_packet_sent(
            now + initial_rtt,
            0,
            burst + 2,
            PACKET_SIZE,
            true,
            &rtt_stats,
        );
        assert_eq!(pacer.burst_tokens, INITIAL_UNPACED_BURST - 1);
    }
}
