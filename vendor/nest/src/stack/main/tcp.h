#ifndef TCP_H
#define TCP_H

#include "socket.h"
#include "tcp_congestion.h"
#include "ip_metrics.h"
#include "tcp_rack.h"
#include "tcp_sack.h"
#include "thread.h"

extern protocol_ops tcp_protocol_ops;

#define MAX_TCP_HDR_LEN 60
#define TCP_RCV_WND_SCALE_DEFAULT 6u

#define TCP_FLAG_FIN 0x01
#define TCP_FLAG_SYN 0x02
#define TCP_FLAG_RST 0x04
#define TCP_FLAG_PSH 0x08
#define TCP_FLAG_ACK 0x10
#define TCP_FLAG_URG 0x20
#define TCP_FLAG_ECE 0x40
#define TCP_FLAG_CWR 0x80

#define TCP_ECN_NOT_ECT 0u
#define TCP_ECN_ECT1    1u
#define TCP_ECN_ECT0    2u
#define TCP_ECN_CE      3u

#define TCP_OOO_SKB_MAX 1024u

#define SEQ_LT(a,b)   ((int32_t)((uint32_t)(a) - (uint32_t)(b)) <  0)
#define SEQ_LEQ(a,b)  ((int32_t)((uint32_t)(a) - (uint32_t)(b)) <= 0)
#define SEQ_GT(a,b)   ((int32_t)((uint32_t)(a) - (uint32_t)(b)) >  0)
#define SEQ_GEQ(a,b)  ((int32_t)((uint32_t)(a) - (uint32_t)(b)) >= 0)

#define TCP_RETRIES2_DEFAULT                 8
#define TCP_ORPHAN_RETRIES_DEFAULT           4
#define TCP_KEEPALIVE_TIMEOUT_MS_DEFAULT    30000u
#define TCP_KEEPALIVE_INTERVAL_MS_DEFAULT    1000u
#define TCP_KEEPALIVE_REPEAT_MAX_DEFAULT       3u
#define TCP_PERSIST_BACKOFF_MS_DEFAULT       1000u
#define TCP_PERSIST_BACKOFF_MS_MAX           4000u
#define TCP_TIMEWAIT_TIMEOUT_MS_DEFAULT      30000u
#define TCP_FINWAIT2_TIMEOUT_MS_DEFAULT      30000u
#define TCP_DELACK_TIMEOUT_MS_DEFAULT       40u
#define TCP_NAGLE_INTERVAL_MS_DEFAULT      10u


#define TCP_KEEPALIVE_RETRY_TIMEOUT_MS_DEFAULT  1000u
#define TCP_CONNECT_TIMEOUT_MS_DEFAULT      1000u
#define TCP_CONNECT_RETRY_MAX               4

#define TCP_TIMER_STOP 0

enum tcp_state {
    TCP_STATE_CLOSED=0,
    TCP_STATE_LISTEN,
    TCP_STATE_SYN_SENT,
    TCP_STATE_SYN_RECEIVED,
    TCP_STATE_ESTABLISHED,
    TCP_STATE_FIN_WAIT_1,
    TCP_STATE_FIN_WAIT_2,
    TCP_STATE_CLOSE_WAIT,
    TCP_STATE_CLOSING,
    TCP_STATE_LAST_ACK,
    TCP_STATE_TIME_WAIT
};

typedef struct tcp_hdr {
    uint16_t sport;
    uint16_t dport;
    uint32_t seq;
    uint32_t ack_seq;
    uint8_t doff_res_flags;
    uint8_t flags;
    uint16_t window;
    uint16_t check;
    uint16_t urg_ptr;
} __attribute__((packed)) tcp_hdr;

typedef struct tcp_option {
    uint8_t kind;
    uint8_t length;
    uint8_t data[0];
} __attribute__((packed)) tcp_option;

enum tcp_option_flags {
    TCP_OPTION_MSS_SEEN            = 1u << 0,
    TCP_OPTION_WINDOW_SCALE_SEEN   = 1u << 1,
    TCP_OPTION_TIMESTAMP_SEEN      = 1u << 2,
    TCP_OPTION_SACK_PERMITTED_SEEN = 1u << 3,
    TCP_OPTION_SACK_SEEN           = 1u << 4,
};

typedef struct tcp_options {
    uint8_t flags;
    uint8_t wnd_scale;
    uint8_t sack_count;
    uint16_t mss;
    uint32_t tsval;
    uint32_t tsecr;
    tcp_sack_block sacks[TCP_MAX_SACK_BLOCKS];
} tcp_options;

typedef struct tcp_skb_tree {
    struct rb_root root;
    uint32_t count;
} tcp_skb_tree;

typedef struct tcp_pcb {
    Socket *sock;
    ip_metrics *metrics;
    enum tcp_state state;
    task *timer_task;

    uint64_t recovery_deadline_ms;
    uint64_t retransmit_deadline_ms;
    uint64_t keepalive_deadline_ms;
    uint64_t persist_deadline_ms;
    uint64_t timewait_deadline_ms;
    uint64_t finwait2_deadline_ms;
    uint64_t ack_deadline_ms;
    uint64_t nagle_deadline_ms;

    uint32_t retransmit_timeout;
    uint32_t keepalive_timeout;
    uint32_t keepalive_interval;
    uint32_t keepalive_retry_timeout;
    uint32_t keepalive_repeat_count;
    uint32_t keepalive_repeat_max;
    uint32_t persist_backoff;
    uint32_t retransmits_out;
    uint32_t persist_probes_out;
    uint32_t retries_max;
    uint32_t timewait_timeout;
    uint32_t finwait2_timeout;
    uint32_t ack_timeout;
    uint8_t ack_pending_segments;
    uint32_t connect_timeout;
    uint32_t connect_retry_times;
    uint32_t nagle_interval;

    uint64_t rtt_meas_time;
    uint32_t rtt_meas_seq;

    list_node syn_list;
    uint32_t syn_list_num;
    list_node accept_list;
    uint32_t accept_list_num;
    Socket *parent_sock;

    tcp_skb_tree retransmit_tree;
    tcp_skb_tree reorder_tree;

    tcp_sack sack;
    tcp_rack rack;
    uint64_t sack_blocks_sent;

    uint32_t rcv_nxt;
    uint32_t last_ack_sent;
    uint32_t rcv_wnd;


    uint32_t rcv_mss;

    uint32_t last_ack;
    uint32_t last_ack_repeat;

    uint32_t snd_wnd;
    uint32_t snd_una;
    uint32_t snd_nxt;
    uint32_t snd_end;
    uint64_t snd_cwnd;
    uint64_t snd_ssthresh;

    uint32_t snd_wl1;
    uint32_t snd_wl2;
    uint32_t peer_mss;
    uint32_t snd_mss;
    uint8_t snd_wnd_scale;
    uint8_t rcv_wnd_scale;
    uint32_t backlog;

    uint32_t snd_last_time;

    uint32_t ts_recent;
    struct {
        uint32_t peer_ts_ok : 1;
        uint32_t peer_wnd_scale_ok : 1;
        uint32_t peer_sack_ok : 1;
        uint32_t recv_fin : 1;
        uint32_t ecn_ok : 1;
        uint32_t ecn_echo_pending : 1;
        uint32_t ecn_cwr_pending : 1;
    } tcp_flag;
    tcp_ca ca;

} tcp_pcb;

void tcp_skb_tree_insert(tcp_skb_tree *tree, skbuff *skb,
                         size_t node_offset);
void tcp_skb_tree_remove(tcp_skb_tree *tree, skbuff *skb,
                         size_t node_offset);
skbuff *tcp_skb_tree_lower_bound(const tcp_skb_tree *tree, uint32_t seq,
                                 size_t node_offset);
skbuff *tcp_skb_tree_prev_lower_bound(const tcp_skb_tree *tree, uint32_t seq,
                                      size_t node_offset);
skbuff *tcp_skb_split(tcp_pcb *pcb, skbuff *skb, uint32_t seq_len);

#define TCP_ADD_RETRASMIT(pcb, skb) \
    tcp_skb_tree_insert(&(pcb)->retransmit_tree, (skb), \
                        offsetof(skbuff, retransmit_node)); \
    tcp_rack_skb_sent((pcb), (skb), (skb)->l4_private.tcp.pkt_send_ms);

#define TCP_REMOVE_RETRASMIT(pcb, skb) do { \
    tcp_skb_tree_remove(&(pcb)->retransmit_tree, (skb), \
                        offsetof(skbuff, retransmit_node)); \
    tcp_sack_set_state((pcb), (skb), 0); \
    tcp_rack_queue_remove((pcb), (skb)); \
} while (0)

#define TCP_TREE_INSERT(pcb, name, skb) \
    tcp_skb_tree_insert(&(pcb)->name##_tree, (skb), \
                        offsetof(skbuff, name##_node))

#define TCP_TREE_FIRST(pcb, name) \
    SKB_FROM_NODE(rb_first(&(pcb)->name##_tree.root), name##_node)
#define TCP_TREE_LAST(pcb, name) \
    SKB_FROM_NODE(rb_last(&(pcb)->name##_tree.root), name##_node)
#define TCP_TREE_NEXT(skb, name) \
    SKB_FROM_NODE(rb_next(&(skb)->name##_node), name##_node)
#define TCP_TREE_PREV(skb, name) \
    SKB_FROM_NODE(rb_prev(&(skb)->name##_node), name##_node)
#define TCP_TREE_LOWER_BOUND(pcb, name, seq) \
    tcp_skb_tree_lower_bound(&(pcb)->name##_tree, (seq), \
                             offsetof(skbuff, name##_node))
#define TCP_TREE_PREV_LOWER_BOUND(pcb, name, seq) \
    tcp_skb_tree_prev_lower_bound(&(pcb)->name##_tree, (seq), \
                                  offsetof(skbuff, name##_node))

static inline uint16_t tcp_encode_window(const tcp_pcb *pcb, uint8_t flags)
{
    uint32_t window = pcb->rcv_wnd;
    if (!(flags & TCP_FLAG_SYN) && pcb->tcp_flag.peer_wnd_scale_ok)
        window >>= pcb->rcv_wnd_scale;
    return (uint16_t)(window > 65535u ? 65535u : window);
}

static inline uint32_t tcp_decode_window(const tcp_pcb *pcb, uint16_t window,
                                         uint8_t flags)
{
    if ((flags & TCP_FLAG_SYN) || !pcb->tcp_flag.peer_wnd_scale_ok)
        return window;
    return (uint32_t)window << pcb->snd_wnd_scale;
}

int tcp_recv(struct skbuff *skb);
void tcp_retransmit_skb(tcp_pcb *pcb, skbuff *skb);
void tcp_update_sndcwnd(tcp_pcb *pcb, uint64_t new_cwnd);
void tcp_update_timer(tcp_pcb *pcb, uint64_t *which,
                      uint64_t deadline_ms, bool override);

static inline uint64_t tcp_flight_size(const tcp_pcb *pcb)
{
    if (pcb->tcp_flag.peer_sack_ok) {
        return pcb->snd_nxt - pcb->snd_una - pcb->sack.sacked_bytes;
    }
    return pcb->snd_nxt - pcb->snd_una;
}
bool tcp_skb_frag(skbuff *skb, uint32_t mtu);
#endif
