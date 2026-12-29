#include "nest.h"

#include "ikcp.h"

#include <limits.h>
#include <stdlib.h>
#include <string.h>

typedef struct nest_packet {
    struct nest_packet* next;
    size_t len;
    uint8_t data[];
} nest_packet_t;

struct nest_kcp {
    ikcpcb* kcp;
    nest_packet_t* head;
    nest_packet_t* tail;
    size_t pending_bytes;
    size_t pending_packets;
    int output_error;
};

#define NEST_KCP_MIN_MTU 50
#define NEST_KCP_MAX_MTU 65535
#define NEST_KCP_MAX_WINDOW 65535u

static int nest_kcp_output_cb(const char* buf, int len, ikcpcb* kcp, void* user)
{
    nest_kcp_t* session = (nest_kcp_t*)user;
    nest_packet_t* packet;
    size_t n;

    (void)kcp;

    if (session == NULL || buf == NULL || len <= 0) {
        if (session != NULL && session->output_error == 0) {
            session->output_error = NEST_ERR_INVALID;
        }
        return -1;
    }

    n = (size_t)len;
    if (n > (size_t)NEST_KCP_MAX_BUFFERED_BYTES ||
        session->pending_bytes > (size_t)NEST_KCP_MAX_BUFFERED_BYTES - n) {
        if (session->output_error == 0) {
            session->output_error = NEST_ERR_BUFFER;
        }
        return -1;
    }

    if (n > SIZE_MAX - sizeof(nest_packet_t)) {
        if (session->output_error == 0) {
            session->output_error = NEST_ERR_BUFFER;
        }
        return -1;
    }

    packet = (nest_packet_t*)malloc(sizeof(nest_packet_t) + n);
    if (packet == NULL) {
        if (session->output_error == 0) {
            session->output_error = NEST_ERR_NOMEM;
        }
        return -1;
    }

    packet->next = NULL;
    packet->len = n;
    memcpy(packet->data, buf, n);

    if (session->tail != NULL) {
        session->tail->next = packet;
    } else {
        session->head = packet;
    }
    session->tail = packet;
    session->pending_bytes += n;
    session->pending_packets++;
    return 0;
}

nest_kcp_t* nest_kcp_create(uint32_t conv, int32_t mtu, uint32_t send_window,
                            uint32_t recv_window)
{
    nest_kcp_t* session;

    if (mtu < NEST_KCP_MIN_MTU || mtu > NEST_KCP_MAX_MTU) {
        return NULL;
    }
    if (send_window == 0 || send_window > NEST_KCP_MAX_WINDOW) {
        return NULL;
    }
    if (recv_window == 0 || recv_window > NEST_KCP_MAX_WINDOW) {
        return NULL;
    }

    session = (nest_kcp_t*)calloc(1, sizeof(*session));
    if (session == NULL) {
        return NULL;
    }

    session->kcp = ikcp_create((IUINT32)conv, session);
    if (session->kcp == NULL) {
        free(session);
        return NULL;
    }

    if (ikcp_setmtu(session->kcp, (int)mtu) != 0) {
        ikcp_release(session->kcp);
        free(session);
        return NULL;
    }

    ikcp_wndsize(session->kcp, (int)send_window, (int)recv_window);
    ikcp_setoutput(session->kcp, nest_kcp_output_cb);

    return session;
}

void nest_kcp_destroy(nest_kcp_t* session)
{
    nest_packet_t* packet;

    if (session == NULL) {
        return;
    }

    if (session->kcp != NULL) {
        ikcp_release(session->kcp);
        session->kcp = NULL;
    }

    packet = session->head;
    while (packet != NULL) {
        nest_packet_t* next = packet->next;
        free(packet);
        packet = next;
    }

    session->head = NULL;
    session->tail = NULL;
    session->pending_bytes = 0;
    session->pending_packets = 0;
    free(session);
}

void nest_kcp_set_nodelay(nest_kcp_t* session, int nodelay, int32_t interval_ms,
                          int32_t resend, int nc)
{
    if (session == NULL || session->kcp == NULL) {
        return;
    }
    (void)ikcp_nodelay(session->kcp, nodelay, (int)interval_ms, (int)resend, nc);
}

int nest_kcp_send(nest_kcp_t* session, const uint8_t* data, size_t len)
{
    size_t mss;
    size_t max_frag;
    size_t count;
    int ret;

    if (session == NULL || session->kcp == NULL || data == NULL) {
        return NEST_ERR_INVALID;
    }
    if (len > (size_t)INT_MAX) {
        return NEST_ERR_INVALID;
    }

    mss = (size_t)session->kcp->mss;
    max_frag = (size_t)session->kcp->max_frag;
    if (mss == 0 || max_frag == 0) {
        return NEST_ERR_INVALID;
    }

    if (len == 0) {
        count = 1;
    } else {
        count = len / mss + ((len % mss) != 0 ? 1u : 0u);
    }
    if (count > max_frag) {
        return NEST_ERR_BUFFER;
    }

    ret = ikcp_send(session->kcp, (const char*)data, (int)len);
    if (ret < 0) {
        return NEST_ERR_NOMEM;
    }
    return NEST_OK;
}

int nest_kcp_recv(nest_kcp_t* session, uint8_t* out, size_t cap,
                  size_t* out_len)
{
    int peek;
    int ret;

    if (session == NULL || session->kcp == NULL || out == NULL || out_len == NULL) {
        return NEST_ERR_INVALID;
    }

    *out_len = 0;
    peek = ikcp_peeksize(session->kcp);
    if (peek < 0) {
        return 0;
    }

    if ((size_t)peek > cap) {
        *out_len = (size_t)peek;
        return NEST_ERR_BUFFER;
    }

    ret = ikcp_recv(session->kcp, (char*)out, peek);
    if (ret < 0 || ret != peek) {
        return NEST_ERR_INVALID;
    }

    *out_len = (size_t)ret;
    return 1;
}

int nest_kcp_update(nest_kcp_t* session, uint32_t now_ms)
{
    int error;

    if (session == NULL || session->kcp == NULL) {
        return NEST_ERR_INVALID;
    }

    session->output_error = 0;
    ikcp_update(session->kcp, (IUINT32)now_ms);

    error = session->output_error;
    session->output_error = 0;
    return error;
}

int nest_kcp_input(nest_kcp_t* session, const uint8_t* data, size_t len)
{
    int ret;

    if (session == NULL || session->kcp == NULL || data == NULL) {
        return NEST_ERR_INVALID;
    }
    if (len == 0 || len > (size_t)INT_MAX) {
        return NEST_ERR_INVALID;
    }

    ret = ikcp_input(session->kcp, (const char*)data, (long)len);
    if (ret != 0) {
        return NEST_ERR_INVALID;
    }
    return NEST_OK;
}

int nest_kcp_flush(nest_kcp_t* session, uint8_t* out, size_t cap,
                   size_t* out_len)
{
    nest_packet_t* packet;
    size_t n;

    if (session == NULL || out == NULL || out_len == NULL) {
        return NEST_ERR_INVALID;
    }

    *out_len = 0;
    packet = session->head;
    if (packet == NULL) {
        return 0;
    }

    n = packet->len;
    if (n > cap) {
        *out_len = n;
        return NEST_ERR_BUFFER;
    }

    memcpy(out, packet->data, n);
    *out_len = n;

    session->head = packet->next;
    if (session->head == NULL) {
        session->tail = NULL;
    }
    session->pending_bytes -= n;
    session->pending_packets--;
    free(packet);

    return 1;
}

int nest_kcp_peek_size(const nest_kcp_t* session)
{
    int peek;

    if (session == NULL || session->kcp == NULL) {
        return NEST_ERR_INVALID;
    }

    peek = ikcp_peeksize(session->kcp);
    return peek < 0 ? 0 : peek;
}

size_t nest_kcp_pending_bytes(const nest_kcp_t* session)
{
    if (session == NULL) {
        return 0;
    }
    return session->pending_bytes;
}

size_t nest_kcp_pending_packets(const nest_kcp_t* session)
{
    if (session == NULL) {
        return 0;
    }
    return session->pending_packets;
}

int nest_kcp_pending_output(const nest_kcp_t* session)
{
    if (session == NULL) {
        return 0;
    }
    if (session->pending_packets > (size_t)INT_MAX) {
        return INT_MAX;
    }
    return (int)session->pending_packets;
}
