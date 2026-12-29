#ifndef IPV6_EXT_H
#define IPV6_EXT_H

#include <stdbool.h>
#include <string.h>

#include "hash.h"
#include "ipv6.h"
#include "list.h"

typedef struct skbuff skbuff;
typedef struct task task;

#define IPQ6_TIMER_INTERVAL 1000u
#define IPQ6_TIMEOUT        5000u

typedef struct ipv6_frag_hdr {
    uint8_t  next_hdr;
    uint8_t  reserved;
    uint16_t frag_off;
    uint32_t id;
} __attribute__((packed)) ipv6_frag_hdr;

#define MAX_IP6_HDR_WITH_EXT_LEN (IPV6_HDR_LEN + sizeof(ipv6_frag_hdr))

#define IPV6_FRAG_OFFSET_MASK  0xFFF8u
#define IPV6_FRAG_MF_MASK      0x0001u

static inline void ipv6_frag_set(ipv6_frag_hdr *fh, uint16_t offset8, bool mf)
{
    uint16_t v = (offset8 << 3) & IPV6_FRAG_OFFSET_MASK;
    if (mf)
        v |= IPV6_FRAG_MF_MASK;
    v = htons(v);
    memcpy(&fh->frag_off, &v, sizeof(v));
}

typedef struct ipq6_key {
    uint32_t id;
    uint8_t  src_ip[16];
    uint8_t  dst_ip[16];
} ipq6_key;

typedef struct ipq6 {
    ipq6_key key;
    hash_node hash_node;
    uint32_t total_len;
    uint32_t received_len;
    uint32_t last_update_time;
    uint16_t unfrag_len;
    uint16_t previous_nh_offset;
    uint8_t next_header;
    struct {
        uint32_t last_recved  : 1;
        uint32_t first_recved : 1;
    } flag;
    list_node frag_head;
} ipq6;

typedef struct ipq6_frag {
    skbuff *skb;
    uint32_t  offset;
    uint32_t  len;
    list_node node;
} ipq6_frag;

bool    ipv6_has_frag(const skbuff *skb);
skbuff *ipv6_defrag(skbuff *skb);
bool    ipv6_frag(skbuff *skb);
void    ipq6_timer(task *tk);

#endif
