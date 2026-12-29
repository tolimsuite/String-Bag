





use std::time::Duration;
use std::time::Instant;

use crate::connection::space::AckedPacket;
use crate::connection::space::{RateSamplePacketState, SentPacket};





#[derive(Debug, Default)]
struct RateSample {

    delivery_rate: u64,



    is_app_limited: bool,


    interval: Duration,


    delivered: u64,


    prior_delivered: u64,


    prior_time: Option<Instant>,


    send_elapsed: Duration,


    ack_elapsed: Duration,


    rtt: Duration,
}




#[derive(Debug)]
pub struct DeliveryRateEstimator {


    delivered: u64,


    delivered_time: Instant,




    first_sent_time: Instant,



    last_app_limited_pkt_num: u64,


    largest_acked_pkt_num: u64,



    last_sent_pkt_num: u64,


    rate_sample: RateSample,
}

impl DeliveryRateEstimator {


    pub fn on_packet_sent(
        &mut self,
        packet: &mut SentPacket,
        bytes_in_flight: u64,
        bytes_lost: u64,
    ) {

        if bytes_in_flight == 0 {
            self.first_sent_time = packet.time_sent;
            self.delivered_time = packet.time_sent;
        }

        packet.rate_sample_state.first_sent_time = Some(self.first_sent_time);
        packet.rate_sample_state.delivered_time = Some(self.delivered_time);
        packet.rate_sample_state.delivered = self.delivered;
        packet.rate_sample_state.is_app_limited = self.is_app_limited();
        packet.rate_sample_state.tx_in_flight = bytes_in_flight;
        packet.rate_sample_state.lost = bytes_lost;

        self.last_sent_pkt_num = packet.pkt_num;
    }



    pub fn update_rate_sample(&mut self, packet: &mut SentPacket) {
        if packet.rate_sample_state.delivered_time.is_none() || packet.time_acked.is_none() {

            return;
        }

        self.delivered = self.delivered.saturating_add(packet.sent_size as u64);


        self.delivered_time = packet.time_acked.unwrap_or(Instant::now());


        if self.rate_sample.prior_time.is_none()
            || packet.rate_sample_state.delivered > self.rate_sample.prior_delivered
        {
            self.rate_sample.prior_delivered = packet.rate_sample_state.delivered;
            self.rate_sample.prior_time = packet.rate_sample_state.delivered_time;
            self.rate_sample.is_app_limited = packet.rate_sample_state.is_app_limited;

            self.first_sent_time = packet.time_sent;
        }


        self.rate_sample.send_elapsed = packet.time_sent.saturating_duration_since(
            packet
                .rate_sample_state
                .first_sent_time
                .unwrap_or(packet.time_sent),
        );
        self.rate_sample.ack_elapsed = self.delivered_time.saturating_duration_since(
            packet
                .rate_sample_state
                .delivered_time
                .unwrap_or(packet.time_sent),
        );
        self.rate_sample.rtt = self
            .delivered_time
            .saturating_duration_since(packet.time_sent);

        self.rate_sample.delivered = self
            .delivered
            .saturating_sub(self.rate_sample.prior_delivered);



        packet.rate_sample_state.delivered_time = None;

        self.largest_acked_pkt_num = packet.pkt_num.max(self.largest_acked_pkt_num);
    }



    pub fn generate_rate_sample(&mut self) {





        if self.is_app_limited() && self.largest_acked_pkt_num > self.last_app_limited_pkt_num {
            self.set_app_limited(false);
        }


        if self.rate_sample.prior_time.is_none() {
            return;
        }


        self.rate_sample.interval = self
            .rate_sample
            .send_elapsed
            .max(self.rate_sample.ack_elapsed);

        self.rate_sample.delivered = self
            .delivered
            .saturating_sub(self.rate_sample.prior_delivered);

        if self.rate_sample.interval.is_zero() {
            return;
        }

        self.rate_sample.delivery_rate = self.rate_sample.delivered * 1_000_000_u64
            / self.rate_sample.interval.as_micros() as u64;
    }


    pub fn set_app_limited(&mut self, is_app_limited: bool) {
        self.last_app_limited_pkt_num = if is_app_limited {
            self.last_sent_pkt_num.max(1)
        } else {
            0
        }
    }



    pub fn is_app_limited(&self) -> bool {
        self.last_app_limited_pkt_num != 0
    }


    pub fn delivered(&self) -> u64 {
        self.delivered
    }


    pub fn sample_delivered(&self) -> u64 {
        self.rate_sample.delivered
    }


    pub fn sample_prior_delivered(&self) -> u64 {
        self.rate_sample.prior_delivered
    }


    pub fn delivery_rate(&self) -> u64 {
        self.rate_sample.delivery_rate
    }


    pub fn sample_rtt(&self) -> Duration {
        self.rate_sample.rtt
    }


    pub fn is_sample_app_limited(&self) -> bool {
        self.rate_sample.is_app_limited
    }
}

impl Default for DeliveryRateEstimator {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            delivered: 0,
            delivered_time: now,
            first_sent_time: now,
            last_app_limited_pkt_num: 0,
            largest_acked_pkt_num: 0,
            last_sent_pkt_num: 0,
            rate_sample: RateSample::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delivery_rate_on_packet_sent() {
        let mut rate_estimator = DeliveryRateEstimator::default();
        let mut bytes_in_flight: u64 = 0;
        let bytes_lost: u64 = 0;
        let now = Instant::now();
        let mut pkt_n1 = SentPacket {
            pkt_num: 1,
            frames: Vec::new(),
            time_sent: now,
            time_acked: None,
            time_lost: None,
            ack_eliciting: true,
            in_flight: true,
            has_data: false,
            sent_size: 240,
            rate_sample_state: Default::default(),
            ..SentPacket::default()
        };

        rate_estimator.on_packet_sent(&mut pkt_n1, bytes_in_flight, bytes_lost);
        assert_eq!(rate_estimator.first_sent_time, now);
        assert_eq!(rate_estimator.delivered_time, now);
        assert_eq!(rate_estimator.last_sent_pkt_num, pkt_n1.pkt_num);
        assert_eq!(pkt_n1.rate_sample_state.first_sent_time, Some(now));
        assert_eq!(pkt_n1.rate_sample_state.delivered_time, Some(now));
        assert_eq!(pkt_n1.rate_sample_state.tx_in_flight, bytes_in_flight);
        assert_eq!(pkt_n1.rate_sample_state.lost, bytes_lost);

        let mut pkt_n2 = SentPacket {
            pkt_num: 2,
            frames: Vec::new(),
            time_sent: now + Duration::from_millis(10),
            time_acked: None,
            time_lost: None,
            ack_eliciting: true,
            in_flight: true,
            has_data: false,
            sent_size: 240,
            rate_sample_state: Default::default(),
            ..SentPacket::default()
        };

        bytes_in_flight += pkt_n1.sent_size as u64;
        rate_estimator.on_packet_sent(&mut pkt_n2, bytes_in_flight, bytes_lost);

        assert_eq!(rate_estimator.first_sent_time, now);
        assert_eq!(rate_estimator.delivered_time, now);
        assert_eq!(rate_estimator.last_sent_pkt_num, pkt_n2.pkt_num);
        assert_eq!(pkt_n2.rate_sample_state.first_sent_time, Some(now));
        assert_eq!(pkt_n2.rate_sample_state.delivered_time, Some(now));
        assert_eq!(pkt_n2.rate_sample_state.tx_in_flight, bytes_in_flight);
        assert_eq!(pkt_n2.rate_sample_state.lost, bytes_lost);
    }

    #[test]
    fn delivery_rate_generate_rate_sample() {
        let mut rate_estimator = DeliveryRateEstimator::default();


        rate_estimator.last_app_limited_pkt_num = 10;
        rate_estimator.largest_acked_pkt_num = 12;


        assert!(rate_estimator.is_app_limited());
        rate_estimator.generate_rate_sample();
        assert!(!rate_estimator.is_app_limited());
        assert_eq!(rate_estimator.delivery_rate(), 0);


        rate_estimator.rate_sample.send_elapsed = Duration::from_millis(20);
        rate_estimator.rate_sample.ack_elapsed = Duration::from_millis(25);
        rate_estimator.rate_sample.prior_delivered = 1200;
        rate_estimator.rate_sample.prior_time = Some(Instant::now());
        rate_estimator.delivered = 7200;

        rate_estimator.generate_rate_sample();
        assert_eq!(
            rate_estimator.rate_sample.interval,
            Duration::from_millis(25)
        );
        assert_eq!(rate_estimator.delivered(), 7200);
        assert_eq!(rate_estimator.sample_delivered(), 6000);
        assert_eq!(rate_estimator.sample_prior_delivered(), 1200);
        assert_eq!(rate_estimator.delivery_rate(), 6_000_000 / 25);
    }

    #[test]
    fn delivery_rate_update_rate_sample() {
        let mut rate_estimator = DeliveryRateEstimator::default();
        let now = Instant::now();
        let mut pkts_part1: Vec<SentPacket> = Vec::new();
        let mut pkts_part2: Vec<SentPacket> = Vec::new();
        let bytes_lost = 0;
        let mut bytes_in_flight = 0;
        let pkt_size: u64 = 240;
        let n_pkts = 5;


        for n in 0..n_pkts {
            pkts_part1.push(SentPacket {
                pkt_num: n,
                frames: Vec::new(),
                time_sent: now,
                time_acked: Some(now + Duration::from_millis(20)),
                time_lost: None,
                ack_eliciting: true,
                in_flight: true,
                has_data: false,
                sent_size: pkt_size as usize,
                rate_sample_state: Default::default(),
                ..SentPacket::default()
            });
        }


        for n in n_pkts..(2 * n_pkts) {
            pkts_part2.push(SentPacket {
                pkt_num: n,
                frames: Vec::new(),
                time_sent: now + Duration::from_millis(5),
                time_acked: Some(now + Duration::from_millis(30)),
                time_lost: None,
                ack_eliciting: true,
                in_flight: true,
                has_data: false,
                sent_size: pkt_size as usize,
                rate_sample_state: Default::default(),
                ..SentPacket::default()
            });
        }

        for pkt in &mut pkts_part1 {
            rate_estimator.on_packet_sent(pkt, bytes_in_flight, bytes_lost);
            bytes_in_flight += pkt.sent_size as u64;
        }


        for pkt in &mut pkts_part1 {
            rate_estimator.update_rate_sample(pkt);
        }
        rate_estimator.generate_rate_sample();
        assert_eq!(rate_estimator.delivered(), pkt_size * n_pkts);
        assert_eq!(rate_estimator.sample_delivered(), pkt_size * n_pkts);
        assert_eq!(rate_estimator.sample_prior_delivered(), 0);
        assert_eq!(
            rate_estimator.delivery_rate(),
            pkt_size * n_pkts * 1000 / 20
        );


        rate_estimator.set_app_limited(true);
        assert_eq!(
            rate_estimator.last_sent_pkt_num,
            pkts_part1.get(pkts_part1.len() - 1).unwrap().pkt_num
        );
        rate_estimator.set_app_limited(false);


        for pkt in &mut pkts_part2 {
            rate_estimator.on_packet_sent(pkt, bytes_in_flight, bytes_lost);
            bytes_in_flight += pkt.sent_size as u64;
        }


        for pkt in &mut pkts_part2 {
            rate_estimator.update_rate_sample(pkt);
        }
        rate_estimator.generate_rate_sample();
        assert_eq!(rate_estimator.delivered(), pkt_size * n_pkts * 2);
        assert_eq!(rate_estimator.sample_delivered(), pkt_size * n_pkts);
        assert_eq!(rate_estimator.sample_prior_delivered(), pkt_size * n_pkts);

        let ack_elapsed = pkts_part2[0]
            .time_acked
            .unwrap()
            .saturating_duration_since(pkts_part1[0].time_acked.unwrap());
        let send_elapsed = pkts_part2[0]
            .time_sent
            .saturating_duration_since(pkts_part1[0].time_sent);
        let sample_rtt = pkts_part2[0]
            .time_acked
            .unwrap()
            .saturating_duration_since(pkts_part2[0].time_sent);
        assert_eq!(rate_estimator.rate_sample.ack_elapsed, ack_elapsed);
        assert_eq!(rate_estimator.rate_sample.send_elapsed, send_elapsed);
        assert_eq!(rate_estimator.sample_rtt(), sample_rtt);
        assert_eq!(
            rate_estimator.delivery_rate(),

            pkt_size * n_pkts * 1000
                / (ack_elapsed.as_millis().max(send_elapsed.as_millis())) as u64
        );
        assert_eq!(rate_estimator.is_sample_app_limited(), false);
    }
}
