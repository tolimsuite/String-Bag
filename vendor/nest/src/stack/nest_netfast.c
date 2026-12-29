#include "../nest.h"

#include <arpa/inet.h>
#include <netinet/in.h>
#include <string.h>

#include "lib/base.h"
#include "lib/hash.h"
#include "lib/list.h"
#include "lib/log.h"
#include "lib/queue.h"
#include "lib/rb_tree.h"
#include "lib/trie.h"
#include "main/init.h"
#include "main/ip_metrics.h"

g_config g_cfg;

const char* nest_netfast_impl_version(void)
{
    return "netfast lib (base/hash/list/rb_tree/trie/queue/log + ip_metrics)";
}

uint32_t nest_netfast_hash(const uint8_t* data, size_t len)
{
    if (data == NULL || len > UINT32_MAX)
        return 0;
    return general_hash_algorithm(data, (uint32_t)len);
}

typedef struct nf_hash_entry {
    hash_node node;
    uint32_t key;
    uint32_t value;
} nf_hash_entry;

static int netfast_test_base(void)
{
    static const uint8_t rfc_data[8] = {
        0x00, 0x01, 0xf2, 0x03, 0xf4, 0xf5, 0xf6, 0xf7
    };
    static const uint8_t ipv4_hdr[20] = {
        0x45, 0x00, 0x00, 0x73, 0x00, 0x00, 0x40, 0x00,
        0x40, 0x11, 0x00, 0x00, 0xc0, 0xa8, 0x00, 0x01,
        0xc0, 0xa8, 0x00, 0xc7
    };

    if (nest_netfast_hash((const uint8_t*)"hello", 5) != 0x4f9f2cabu)
        return -1;
    uint16_t rfc = checksum(rfc_data, sizeof(rfc_data), 0);
    uint16_t hdr = checksum(ipv4_hdr, sizeof(ipv4_hdr), 0);
    uint16_t proto = checksum_protocol(rfc_data, sizeof(rfc_data),
                                       inet_addr("192.168.0.1"),
                                       inet_addr("192.168.0.2"), 17);
    if (rfc != 0x220d && rfc != 0x0d22)
        return -2;
    if (hdr != 0xb861 && hdr != 0x61b8)
        return -3;
    if (proto != 0xa09f && proto != 0x9fa0)
        return -4;
    return 0;
}

static int netfast_test_hash(void)
{
    nf_hash_entry entries[8];
    nf_hash_entry duplicate;
    hash* h = hash_create_safe(
        16, HASH_KEY_OFFSET(nf_hash_entry, node, key), sizeof(uint32_t));

    if (h == NULL)
        return -1;

    for (uint32_t i = 0; i < 8; ++i) {
        memset(&entries[i], 0, sizeof(entries[i]));
        entries[i].key = i;
        entries[i].value = i + 100;
        if (!hash_add_node(h, &entries[i].node)) {
            hash_destroy(h);
            return -2;
        }
    }

    memset(&duplicate, 0, sizeof(duplicate));
    duplicate.key = 3;
    if (hash_add_node(h, &duplicate.node)) {
        hash_destroy(h);
        return -3;
    }

    uint32_t key = 5;
    hash_node* found = hash_find_node(h, &key);
    if (found != &entries[5].node ||
        HASH_CONTAINER_OF(found, nf_hash_entry, node)->value != 105 ||
        atomic_load_explicit(&h->element_count, memory_order_acquire) != 8) {
        hash_destroy(h);
        return -4;
    }

    key = 4;
    if (hash_del_key(h, &key) != &entries[4].node ||
        hash_find_node(h, &key) != NULL) {
        hash_destroy(h);
        return -5;
    }
    hash_del_node(h, &entries[0].node);
    for (uint32_t i = 1; i < 8; ++i) {
        if (i != 4)
            hash_del_node(h, &entries[i].node);
    }
    if (!hash_is_empty(h)) {
        hash_destroy(h);
        return -6;
    }

    hash_destroy(h);
    return 0;
}

static int netfast_list_compare(list_node* curr, list_node* add)
{
    if (curr->element > add->element)
        return 1;
    if (curr->element < add->element)
        return -1;
    return 0;
}

static int netfast_test_list(void)
{
    list_node head = {0};
    list_node* n3 = create_list_node(3);
    list_node* n1 = create_list_node(1);
    list_node* n2 = create_list_node(2);
    list_node* dup = create_list_node(1);

    if (n3 == NULL || n1 == NULL || n2 == NULL || dup == NULL) {
        destroy_list_node(n3, NULL);
        destroy_list_node(n1, NULL);
        destroy_list_node(n2, NULL);
        destroy_list_node(dup, NULL);
        return -1;
    }

    if (add_list_node_compare(&head, n3, netfast_list_compare) != 0 ||
        add_list_node_compare(&head, n1, netfast_list_compare) != 0 ||
        add_list_node_compare(&head, n2, netfast_list_compare) != 0 ||
        add_list_node_compare(&head, dup, netfast_list_compare) == 0) {
        destroy_list_node(dup, NULL);
        clear_list_head(&head, NULL);
        return -2;
    }
    destroy_list_node(dup, NULL);

    uint64_t expected = 1;
    list_node* node;
    FOR_EACH_LIST(&head, node) {
        if (node->element != expected) {
            clear_list_head(&head, NULL);
            return -3;
        }
        expected++;
    }
    if (expected != 4 || !list_element_exist(&head, 2) ||
        list_element_exist(&head, 9)) {
        clear_list_head(&head, NULL);
        return -4;
    }

    list_node* first = head.next;
    remove_list_node(first);
    destroy_list_node(first, NULL);
    clear_list_head(&head, NULL);
    return 0;
}

typedef struct nf_rb_item {
    struct rb_node node;
    uint64_t key;
} nf_rb_item;

static int netfast_test_rb_tree(void)
{
    struct rb_root root = RB_ROOT;
    nf_rb_item items[64];
    uint64_t prev = 0;
    int count = 0;

    for (uint64_t i = 0; i < 64; ++i) {
        items[i].key = (i * 37u) % 64u;
        rb_init_node(&items[i].node);
    }

    for (uint64_t i = 0; i < 64; ++i) {
        struct rb_node** link = &root.rb_node;
        struct rb_node* parent = NULL;
        while (*link != NULL) {
            parent = *link;
            nf_rb_item* cur = rb_entry(parent, nf_rb_item, node);
            if (items[i].key < cur->key)
                link = &(*link)->rb_left;
            else
                link = &(*link)->rb_right;
        }
        rb_link_node(&items[i].node, parent, link);
        rb_insert_color(&items[i].node, &root);
    }

    for (struct rb_node* n = rb_first(&root); n != NULL; n = rb_next(n)) {
        nf_rb_item* item = rb_entry(n, nf_rb_item, node);
        if (count > 0 && item->key <= prev)
            return -1;
        prev = item->key;
        count++;
    }
    if (count != 64)
        return -2;

    struct rb_node* last = rb_last(&root);
    struct rb_node* before_last = rb_prev(last);
    if (last == NULL ||
        rb_entry(last, nf_rb_item, node)->key != 63 ||
        before_last == NULL ||
        rb_entry(before_last, nf_rb_item, node)->key != 62) {
        return -3;
    }

    for (uint64_t i = 0; i < 64; ++i) {
        if ((items[i].key & 1u) == 0)
            rb_erase(&items[i].node, &root);
    }

    count = 0;
    prev = 0;
    for (struct rb_node* n = rb_first(&root); n != NULL; n = rb_next(n)) {
        nf_rb_item* item = rb_entry(n, nf_rb_item, node);
        if ((item->key & 1u) == 0 || (count > 0 && item->key <= prev))
            return -4;
        prev = item->key;
        count++;
    }
    if (count != 32)
        return -5;

    for (uint64_t i = 0; i < 64; ++i) {
        if ((items[i].key & 1u) != 0)
            rb_erase(&items[i].node, &root);
    }
    if (!RB_EMPTY_ROOT(&root))
        return -6;

    return 0;
}

static int nf_trie_add(trie_node* node, uint64_t element)
{
    node->element = element;
    node->exist_element = true;
    return 0;
}

static int nf_trie_delete(trie_node* node, uint64_t element)
{
    (void)element;
    node->element = 0;
    node->exist_element = false;
    return 0;
}

static uint64_t nf_trie_search(trie_node* node, void* argv)
{
    (void)argv;
    return node->element;
}

static int netfast_test_trie(void)
{
    trie t;
    memset(&t, 0, sizeof(t));
    t.type = TRIE_IPV4;
    t.cb_add = nf_trie_add;
    t.cb_delete = nf_trie_delete;
    t.cb_search = nf_trie_search;
    TRIE_INIT_RWLOCK(&t, true);

    uint32_t default_net = htonl(0x00000000u);
    uint32_t net8 = htonl(0x0a000000u);
    uint32_t net16 = htonl(0x0a010000u);
    uint32_t host = htonl(0x0a010203u);
    uint32_t other8 = htonl(0x0a020001u);
    uint32_t other_net = htonl(0x0b000001u);

    if (add_trie_element(&t, default_net, 0, 3) != 0 ||
        add_trie_element(&t, net8, 8, 1) != 0 ||
        add_trie_element(&t, net16, 16, 2) != 0) {
        TRIE_DESTROY_RWLOCK(&t);
        return -1;
    }
    if (search_trie_element(&t, host, 32, true, NULL) != 2 ||
        search_trie_element(&t, other8, 32, true, NULL) != 1 ||
        search_trie_element(&t, other_net, 32, true, NULL) != 3 ||
        search_trie_element(&t, host, 32, false, NULL) != 0 ||
        search_trie_element(&t, net16, 16, false, NULL) != 2) {
        TRIE_DESTROY_RWLOCK(&t);
        return -2;
    }
    if (delete_trie_element(&t, net16, 16, 2) != 0 ||
        search_trie_element(&t, host, 32, true, NULL) != 1) {
        TRIE_DESTROY_RWLOCK(&t);
        return -3;
    }
    if (delete_trie_element(&t, net8, 8, 1) != 0 ||
        search_trie_element(&t, host, 32, true, NULL) != 3) {
        TRIE_DESTROY_RWLOCK(&t);
        return -4;
    }

    trie_clear(&t, NULL);
    TRIE_DESTROY_RWLOCK(&t);
    return 0;
}

static int netfast_test_queue(void)
{
    queue q;
    list_node n1 = {0};
    list_node n2 = {0};
    list_node n3 = {0};
    n1.element = 11;
    n2.element = 22;
    n3.element = 33;

    init_queue(&q);
    add_queue(&q, &n1);
    add_queue(&q, &n2);
    if (q.element_number != 2 || get_queue_first(&q) != &n1 ||
        get_queue_last(&q) != &n2 || !queue_exist(&q, 22)) {
        return -1;
    }
    if (pop_queue(&q) != &n1)
        return -2;
    add_queue_first(&q, &n3);
    if (pop_queue_last(&q) != &n2)
        return -3;
    if (pop_queue(&q) != &n3 || pop_queue(&q) != NULL || !QUEUE_EMPTY(&q))
        return -4;

    mpsc_queue mq;
    mpscq_node m1;
    mpscq_node m2;
    mpscq_init(&mq);
    mpscq_push(&mq, &m1);
    mpscq_push(&mq, &m2);
    if (mpscq_is_empty(&mq) || mpscq_pop(&mq) != &m1 ||
        mpscq_pop(&mq) != &m2 || !mpscq_is_empty(&mq)) {
        return -5;
    }

    notify_queue nq;
    mpscq_node qn;
    if (notify_queue_init(&nq) != 0)
        return -6;
    notify_queue_push(&nq, &qn);
    if (notify_queue_is_empty(&nq) || notify_queue_pop(&nq) != &qn) {
        notify_queue_close(&nq);
        return -7;
    }
    notify_queue_drain(&nq);
    notify_queue_notify(&nq);
    notify_queue_drain(&nq);
    notify_queue_close(&nq);
    return 0;
}

static int netfast_test_log(void)
{
    log_rate_limit limit = LOG_RATE_LIMIT_INIT;

    g_cfg.logfile[0] = '\0';
    if (log_init() != -1)
        return -1;
    log_out("netfast self-test");
    log_out_limited(&limit, "netfast self-test limited");
    return 0;
}

static int netfast_test_ip_metrics(void)
{
    uint8_t dip[16] = {192, 168, 1, 2, 0};
    ip_metrics* metrics;

    if (ip_metrics_init() != 0)
        return -1;
    metrics = ip_metrics_get(AF_INET, dip, 7);
    if (metrics == NULL) {
        hash_destroy(ip_metrics_hash_v4);
        hash_destroy(ip_metrics_hash_v6);
        ip_metrics_hash_v4 = NULL;
        ip_metrics_hash_v6 = NULL;
        return -2;
    }

    if (ip_metrics_default_rto() != IP_METRICS_RTO_MIN_MS ||
        ip_metrics_srtt(metrics) != IP_METRICS_RTO_MIN_MS ||
        ip_metrics_sample(metrics, 500) != 1500 ||
        ip_metrics_sample(metrics, 700) != 1473 ||
        ip_metrics_srtt(metrics) != 525) {
        PUT_REF(metrics);
        hash_destroy(ip_metrics_hash_v4);
        hash_destroy(ip_metrics_hash_v6);
        ip_metrics_hash_v4 = NULL;
        ip_metrics_hash_v6 = NULL;
        return -3;
    }

    if (!ip_metrics_update_pmtu(metrics, 1400, 1500, 1000) ||
        ip_metrics_pmtu(metrics, 1500, 1000) != 1400 ||
        ip_metrics_update_pmtu(metrics, 1450, 1500, 2000) ||
        ip_metrics_pmtu(metrics, 1500, 601001) != 1500 ||
        ip_metrics_backoff(6000) != IP_METRICS_RTO_MAX_MS) {
        PUT_REF(metrics);
        hash_destroy(ip_metrics_hash_v4);
        hash_destroy(ip_metrics_hash_v6);
        ip_metrics_hash_v4 = NULL;
        ip_metrics_hash_v6 = NULL;
        return -4;
    }

    PUT_REF(metrics);
    hash_destroy(ip_metrics_hash_v4);
    hash_destroy(ip_metrics_hash_v6);
    ip_metrics_hash_v4 = NULL;
    ip_metrics_hash_v6 = NULL;
    return 0;
}

int nest_netfast_self_test(void)
{
    int ret;

    if ((ret = netfast_test_base()) != 0)
        return ret;
    if ((ret = netfast_test_hash()) != 0)
        return -10 + ret;
    if ((ret = netfast_test_list()) != 0)
        return -20 + ret;
    if ((ret = netfast_test_rb_tree()) != 0)
        return -30 + ret;
    if ((ret = netfast_test_trie()) != 0)
        return -40 + ret;
    if ((ret = netfast_test_queue()) != 0)
        return -50 + ret;
    if ((ret = netfast_test_log()) != 0)
        return -60 + ret;
    if ((ret = netfast_test_ip_metrics()) != 0)
        return -70 + ret;
    return 0;
}
