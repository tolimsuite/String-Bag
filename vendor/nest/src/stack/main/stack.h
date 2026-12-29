#ifndef STACK_H
#define STACK_H

#include <errno.h>
#include <pthread.h>
#include <stdint.h>
#include <unistd.h>

#include "base.h"
#include "hash.h"
#include "list.h"
#include "queue.h"
#include "req.h"
#include "socket.h"
#include "thread.h"

typedef struct worker worker;

typedef struct Socket Socket;
typedef struct req req;
typedef enum req_status req_status;

typedef struct protocol_map {
    bind_table *bound_table4;
    bind_table *bound_table6;
    hash *tuple_hash4;
    hash *tuple_hash6;
} protocol_map;

typedef struct stack_maps {
    protocol_map udp;
    protocol_map tcp;
} stack_maps;

extern stack_maps *g_stack_maps;

static inline bind_table *udp_bound_table(int family)
{
    return family == AF_INET6
        ? g_stack_maps->udp.bound_table6
        : g_stack_maps->udp.bound_table4;
}
static inline hash *udp_tuple_hash(int family)
{
    return family == AF_INET6
        ? g_stack_maps->udp.tuple_hash6
        : g_stack_maps->udp.tuple_hash4;
}
static inline bind_table *tcp_bound_table(int family)
{
    return family == AF_INET6
        ? g_stack_maps->tcp.bound_table6
        : g_stack_maps->tcp.bound_table4;
}
static inline hash *tcp_tuple_hash(int family)
{
    return family == AF_INET6
        ? g_stack_maps->tcp.tuple_hash6
        : g_stack_maps->tcp.tuple_hash4;
}


typedef struct stack_instance {
    int netlink_fd;
    task *time_task;
    notify_queue req_msg;
    task *req_task;

    notify_queue pkt_msg;
    task *pkt_task;

    hash *ipq_hash;
    task *ipq_timer_task;

    hash *ipq6_hash;
    task *ipq6_timer_task;

} stack_instance;

void stack_process_request(req *r);
int stack_instance_init(stack_instance *s, thread *master);

void stack_wait_request(Socket *sock, req *req, req_status status);
void stack_wait_timeout_cb(task *tk);
void stack_wait_request_until(Socket *sock, req *req, req_status status, uint64_t expire);

void stack_request_pending_cb(Socket *sock, void *value, enum notify_event event);
#endif
