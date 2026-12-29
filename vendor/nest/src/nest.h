#ifndef NEST_NEST_H
#define NEST_NEST_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define NEST_VERSION_MAJOR 0
#define NEST_VERSION_MINOR 1
#define NEST_VERSION_PATCH 0
#define NEST_VERSION_STRING "0.1.0"

#define NEST_OK 0
#define NEST_ERR_INVALID (-1)
#define NEST_ERR_NOMEM (-2)
#define NEST_ERR_BUFFER (-3)

#define NEST_KCP_MAX_BUFFERED_BYTES (8u * 1024u * 1024u)

const char* nest_version(void);
const char* nest_kcp_impl_version(void);
const char* nest_msquic_impl_version(void);
const char* nest_netfast_impl_version(void);

uint32_t nest_msquic_toeplitz_hash(const uint8_t* key, size_t key_len,
                                   const uint8_t* data, size_t len);
int nest_msquic_self_test(void);

uint32_t nest_netfast_hash(const uint8_t* data, size_t len);
int nest_netfast_self_test(void);

typedef struct nest_kcp nest_kcp_t;

nest_kcp_t* nest_kcp_create(uint32_t conv, int32_t mtu, uint32_t send_window,
                            uint32_t recv_window);

void nest_kcp_destroy(nest_kcp_t* session);

void nest_kcp_set_nodelay(nest_kcp_t* session, int nodelay, int32_t interval_ms,
                          int32_t resend, int nc);

int nest_kcp_send(nest_kcp_t* session, const uint8_t* data, size_t len);

int nest_kcp_recv(nest_kcp_t* session, uint8_t* out, size_t cap,
                  size_t* out_len);

int nest_kcp_update(nest_kcp_t* session, uint32_t now_ms);

int nest_kcp_input(nest_kcp_t* session, const uint8_t* data, size_t len);

int nest_kcp_flush(nest_kcp_t* session, uint8_t* out, size_t cap,
                   size_t* out_len);

int nest_kcp_peek_size(const nest_kcp_t* session);

size_t nest_kcp_pending_bytes(const nest_kcp_t* session);
size_t nest_kcp_pending_packets(const nest_kcp_t* session);
int nest_kcp_pending_output(const nest_kcp_t* session);

#ifdef __cplusplus
}
#endif

#endif
