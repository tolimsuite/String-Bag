#ifndef IP_METRICS_H
#define IP_METRICS_H

#include <stdbool.h>
#include <stdint.h>

#include "base.h"
#include "hash.h"

#define IP_METRICS_RTO_MAX_MS 10000u
#define IP_METRICS_RTO_MIN_MS 1000u

typedef struct ip_metrics_key {
    uint8_t dip[16];
    uint32_t ifindex;
} ip_metrics_key;

typedef struct ip_metrics {
    ref_info ref;
    hash_node node;
    ip_metrics_key key;
    int family;
    _Atomic uint32_t rtt;
    _Atomic uint32_t last_rtt_ms;
    _Atomic uint32_t rttvar;
    _Atomic uint32_t pmtu;
    _Atomic uint64_t pmtu_updated_ms;
} ip_metrics;

extern hash *ip_metrics_hash_v4;
extern hash *ip_metrics_hash_v6;

ip_metrics *ip_metrics_get(int family, const uint8_t *dip, uint32_t ifindex);
bool ip_metrics_update_pmtu(ip_metrics *metrics, uint32_t mtu,
                            uint32_t link_mtu, uint64_t now_ms);
uint32_t ip_metrics_pmtu(const ip_metrics *metrics, uint32_t link_mtu,
                         uint64_t now_ms);

int ip_metrics_init(void);

uint32_t ip_metrics_default_rto(void);
uint32_t ip_metrics_srtt(const ip_metrics *metrics);
uint32_t ip_metrics_sample(ip_metrics *metrics, uint32_t measured_rtt);
uint32_t ip_metrics_rto(const ip_metrics *metrics);
uint32_t ip_metrics_backoff(uint32_t rto);

#endif
