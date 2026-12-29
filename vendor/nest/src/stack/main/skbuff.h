#ifndef SKBUFF_H
#define SKBUFF_H

#include <netinet/in.h>
#include <stdbool.h>
#include <stdint.h>
#include <string.h>

#include "frame_cache.h"
#include "list.h"
#include "queue.h"
#include "rb_tree.h"
#include "xdp.h"

struct Socket;
struct worker;
struct route_info;
struct arp_info;
typedef struct if_info if_info;

struct ipv4_hdr;
struct ether_hdr;
struct udp_hdr;
struct tcp_hdr;
struct ipv6_hdr;
struct icmp_hdr;

typedef struct skbuff {
    mpscq_node node;
    int (*process)(struct skbuff *skb);

    int family;
    int protocol;
    uint16_t tx_checksum_offset;
    struct Socket *sock;
    union {
        struct {
            uint32_t seq;
            uint32_t seq_end;
            uint8_t flag;
            uint8_t sack_state;
            uint8_t ip_ecn;
            uint64_t pkt_send_ms;
        } tcp;
    } l4_private;
    union {
        struct ether_hdr *ether_hdr;
        void *l2_hdr;
    };
    union {
        struct ipv4_hdr *ipv4_hdr;
        struct ipv6_hdr *ipv6_hdr;
        void *l3_hdr;
    };
    union {
    struct udp_hdr *udp_hdr;
    struct tcp_hdr *tcp_hdr;
    struct icmp_hdr *icmp_hdr;
    void *l4_hdr;
    };

    struct {
        uint32_t is_clone : 1;
        uint32_t is_copy : 1;
        uint32_t is_frag : 1;
        uint32_t is_defrag : 1;
        uint32_t is_forward : 1;
        uint32_t is_hw_rcv_checksum : 1;
    } flag;
    union {
        list_node frag_list;
        struct rb_node reorder_node;
    };
    list_node queue_node;
    list_node tx_node;
    list_node rack_node;
    struct rb_node retransmit_node;

    if_info *recv_if;
    uint32_t data_num;
    uint32_t data_total_len;
    data_info data0;
    struct route_info *route;
    uint64_t route_generation;
    uint8_t route_dest[16];
    uint32_t route_scope_id;
    ref_info ref;
} skbuff;

static inline skbuff *skb_from_node(const void *node, size_t offset)
{
    if (!node)
        return NULL;
    return (skbuff *)((const uint8_t *)node - offset);
}

#define SKB_FROM_NODE(n, member) \
    skb_from_node((n), offsetof(skbuff, member))
static inline data_info *skb_end_data_info(skbuff *skb) {
    data_info *end = &skb->data0;
    while (end->next)
        end = end->next;
    return end;
}

static inline uint8_t *skb_start(skbuff *skb)
{
    return skb->data0.start;
}
static inline uint8_t *skb_end(skbuff *skb)
{
    return skb_end_data_info(skb)->end;
}
static inline uint32_t skb_data0_len(const skbuff *skb)
{
    return (uint32_t)(skb->data0.end - skb->data0.start);
}

static inline uint32_t skb_pre_space(skbuff *skb)
{
    return (uint32_t)(skb->data0.start - skb->data0.buf_start);
}

static inline uint32_t skb_end_space(skbuff *skb)
{
    data_info *di = skb_end_data_info(skb);
    return (uint32_t)(di->buf_end - di->end);
}
uint8_t *skb_consume(skbuff *skb, uint32_t size, bool linear);
int  skb_send_frags(skbuff *skb);
void skb_free_frag_list(skbuff *skb);
bool skb_data_expand(skbuff *skb, uint32_t size, bool begin);
uint8_t *skb_data_push(skbuff *skb, uint32_t size, uint32_t alloc_size);
uint8_t *skb_data_put(skbuff *skb, uint32_t size, uint32_t alloc_size);

static inline uint32_t skb_data_len(const skbuff *skb)
{
    return skb->data_total_len;
}
static inline void skb_reserve(skbuff *skb, uint32_t size) {
    skb->data0.start += size;
    skb->data0.end += size;
}

void skb_truncate(skbuff *skb, uint32_t new_len);
bool skb_data_append(skbuff *skb, const void *buf, uint32_t size,
                     uint32_t alloc_size);
bool skb_append_skb(skbuff *a, skbuff *b);
skbuff *skb_alloc(uint32_t size);
skbuff *skb_alloc_with_data_info(data_info *infos);
skbuff *skb_clone(skbuff *skb);
skbuff *skb_copy(skbuff *skb);
skbuff *skb_split(skbuff *skb, uint32_t len);
uint16_t skb_checksum(const skbuff *skb, uint32_t len, uint32_t start_sum);
uint16_t skb_checksum_protocol(const skbuff *skb, uint32_t len,
                              uint32_t saddr, uint32_t daddr, uint8_t protocol);
uint16_t skb_checksum_protocol6(const skbuff *skb, uint32_t len,
                                const uint8_t saddr[16],
                                const uint8_t daddr[16], uint8_t protocol);
bool skb_copy_bits(const skbuff *skb, uint32_t offset, void *dst, uint32_t len);
void skb_destroy(skbuff *skb);

bool skb_frag(skbuff *skb, uint32_t frag_len);

#endif
