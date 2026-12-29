#ifndef TCP_RACK_H
#define TCP_RACK_H

#include <stdbool.h>
#include <stdint.h>

#include "queue.h"

#define TCP_RACK_REO_WND_MS(rtt_ms) \
    ((uint64_t)(rtt_ms) + (uint64_t)(rtt_ms) / 4u)

struct tcp_pcb;
struct skbuff;



typedef struct tcp_rack {
    uint64_t last_send_acked_ms;
    uint32_t last_send_acked_end_seq;

    queue unacked_queue;
} tcp_rack;

void tcp_rack_init(struct tcp_pcb *pcb);

void tcp_rack_skb_sent(struct tcp_pcb *pcb, struct skbuff *skb,
                         uint64_t send_ms);

void tcp_rack_queue_remove(struct tcp_pcb *pcb, struct skbuff *skb);

void tcp_rack_update_skb(struct tcp_pcb *pcb, struct skbuff *skb);


void tcp_rack_update_last_acked(struct tcp_pcb *pcb,
                                struct skbuff *skb);
bool tcp_rack_skb_lost(struct tcp_pcb *pcb, struct skbuff *skb);

void tcp_rack_retransmit_lost(struct tcp_pcb *pcb);
void tcp_rack_update_timer(struct tcp_pcb *pcb);



#endif
