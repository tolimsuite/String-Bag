#ifndef TROCHILUS_TROCHILUS_H
#define TROCHILUS_TROCHILUS_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define TROCHILUS_OK 0
#define TROCHILUS_ERR_INVALID_ARG (-1)
#define TROCHILUS_ERR_BUFFER_TOO_SMALL (-2)
#define TROCHILUS_ERR_CONNECT (-3)
#define TROCHILUS_ERR_TIMEOUT (-4)
#define TROCHILUS_ERR_IO (-5)
#define TROCHILUS_ERR_INTERNAL (-6)

const char* trochilus_version(void);
const char* trochilus_brynet_version(void);

int trochilus_loopback_echo(const uint8_t* input,
                            size_t len,
                            uint8_t* out,
                            size_t out_cap,
                            size_t* out_len);

const char* trochilus_xtcp_version(void);

int trochilus_xtcp_self_test(void);

#ifdef __cplusplus
}
#endif

#endif
