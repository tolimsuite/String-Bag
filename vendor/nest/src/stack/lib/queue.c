#include "queue.h"

#include <errno.h>
#include <fcntl.h>
#include <unistd.h>

#if defined(__linux__)
#include <sys/eventfd.h>
#endif

void init_queue(queue *q)
{
    q->first.next = &q->last;
    q->first.pre = NULL;
    q->last.pre = &q->first;
    q->last.next = NULL;
    q->element_number = 0;
}

void add_queue(queue *q, list_node *node)
{
    add_list_node_pre(&q->last, node);
    q->element_number++;
}

void add_queue_first(queue *q, list_node *node)
{
    add_list_node(&q->first, node);
    q->element_number++;
}

list_node *get_queue_first(queue *q)
{
    if (!q->element_number)
        return NULL;
    return q->first.next;
}

list_node *get_queue_last(queue *q)
{
    if (!q->element_number)
        return NULL;
    return q->last.pre;
}

list_node *pop_queue(queue *q)
{
    if (!q->element_number)
        return NULL;
    list_node *node = q->first.next;
    remove_list_node(node);
    q->element_number--;
    return node;
}

list_node *pop_queue_last(queue *q)
{
    if (!q->element_number)
        return NULL;
    list_node *node = q->last.pre;
    remove_list_node(node);
    q->element_number--;
    return node;
}

bool queue_exist(queue *q, uint64_t element)
{
    QUEUE_FOR_EACH(q, node) {
        if (node->element == element)
            return true;
    }
    return false;
}

void mpscq_node_init(mpscq_node *n)
{
    atomic_store_explicit(&n->next, NULL, memory_order_relaxed);
}

void mpscq_init(mpsc_queue *q)
{
    mpscq_node_init(&q->stub);
    atomic_init(&q->head, &q->stub);
    q->tail = &q->stub;
}

void mpscq_push(mpsc_queue *q, mpscq_node *n)
{
    mpscq_node_init(n);
    mpscq_node *prev = atomic_exchange_explicit(&q->head, n, memory_order_acq_rel);
    atomic_store_explicit(&prev->next, n, memory_order_release);
}

mpscq_node *mpscq_pop(mpsc_queue *q)
{
    mpscq_node *tail = q->tail;
    mpscq_node *next = atomic_load_explicit(&tail->next, memory_order_acquire);

    if (tail == &q->stub) {
        if (next == NULL) {
            return NULL;
        }
        q->tail = next;
        tail = next;
        next = atomic_load_explicit(&tail->next, memory_order_acquire);
    }

    if (next != NULL) {
        q->tail = next;
        return tail;
    }

    mpscq_node *head = atomic_load_explicit(&q->head, memory_order_acquire);
    if (tail != head) {
        return NULL;
    }

    mpscq_push(q, &q->stub);

    next = atomic_load_explicit(&tail->next, memory_order_acquire);
    if (next != NULL) {
        q->tail = next;
        return tail;
    }

    return NULL;
}

bool mpscq_is_empty(mpsc_queue *q)
{
    mpscq_node *tail = q->tail;
    if (tail != &q->stub)
        return false;
    mpscq_node *next = atomic_load_explicit(&tail->next, memory_order_acquire);
    return next == NULL;
}

int notify_queue_init(notify_queue *nq)
{
    mpscq_init(&nq->q);
    atomic_init(&nq->pending, 0);
#if defined(__linux__)
    nq->efd = eventfd(0, EFD_NONBLOCK | EFD_CLOEXEC);
    return nq->efd >= 0 ? 0 : -1;
#else
    int fds[2];
    nq->efd = -1;
    nq->wfd = -1;
    if (pipe(fds) != 0)
        return -1;
    for (int i = 0; i < 2; i++) {
        int flags = fcntl(fds[i], F_GETFL, 0);
        if (flags < 0 || fcntl(fds[i], F_SETFL, flags | O_NONBLOCK) < 0 ||
            fcntl(fds[i], F_SETFD, FD_CLOEXEC) < 0) {
            close(fds[0]);
            close(fds[1]);
            return -1;
        }
    }
    nq->efd = fds[0];
    nq->wfd = fds[1];
    return 0;
#endif
}

void notify_queue_close(notify_queue *nq)
{
    if (nq->efd >= 0)
        close(nq->efd);
    nq->efd = -1;
#if !defined(__linux__)
    if (nq->wfd >= 0)
        close(nq->wfd);
    nq->wfd = -1;
#endif
    atomic_store_explicit(&nq->pending, 0, memory_order_relaxed);
}

void notify_queue_drain(notify_queue *nq)
{
#if defined(__linux__)
    eventfd_t value;
    while (eventfd_read(nq->efd, &value) != 0 && errno == EINTR) {}
#else
    uint8_t buf[64];
    for (;;) {
        ssize_t n = read(nq->efd, buf, sizeof(buf));
        if (n > 0)
            continue;
        if (n < 0 && errno == EINTR)
            continue;
        break;
    }
#endif
    atomic_store_explicit(&nq->pending, 0, memory_order_release);
}

void notify_queue_notify(notify_queue *nq)
{
    unsigned int expect = 0;
    if (!atomic_compare_exchange_strong_explicit(&nq->pending,
                                        &expect, 1,
                                        memory_order_acq_rel,
                                        memory_order_relaxed)) {
        return;
    }

#if defined(__linux__)
    if (eventfd_write(nq->efd, 1) != 0) {
        atomic_store_explicit(&nq->pending, 0, memory_order_release);
    }
#else
    const uint8_t one = 1;
    ssize_t written;
    do {
        written = write(nq->wfd, &one, sizeof(one));
    } while (written < 0 && errno == EINTR);
    if (written != (ssize_t)sizeof(one) &&
        !(written < 0 && errno == EAGAIN)) {
        atomic_store_explicit(&nq->pending, 0, memory_order_release);
    }
#endif
}

void notify_queue_push(notify_queue *nq, mpscq_node *node)
{
    mpscq_push(&nq->q, node);
    notify_queue_notify(nq);
}

mpscq_node *notify_queue_pop(notify_queue *nq)
{
    return mpscq_pop(&nq->q);
}

bool notify_queue_is_empty(notify_queue *nq)
{
    return mpscq_is_empty(&nq->q);
}
