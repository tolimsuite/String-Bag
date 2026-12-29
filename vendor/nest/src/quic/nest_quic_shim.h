#ifndef NEST_QUIC_SHIM_H
#define NEST_QUIC_SHIM_H

#include <assert.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "inc/msquic_posix.h"

#ifndef IS_POWER_OF_TWO
#define IS_POWER_OF_TWO(x) (((x) != 0) && (((x) & ((x) - 1)) == 0))
#endif

#ifndef CXPLAT_MIN
#define CXPLAT_MIN(a, b) (((a) < (b)) ? (a) : (b))
#endif

#define CXPLAT_STATIC_ASSERT(X, Y) _Static_assert(X, #Y)
#define CXPLAT_DBG_ASSERT(exp) assert(exp)
#define CXPLAT_FRE_ASSERT(exp) assert(exp)
#define CXPLAT_FRE_ASSERTMSG(exp, msg) assert(exp)
#define CXPLAT_DBG_ASSERTMSG(exp, msg) assert(exp)
#define CxPlatZeroMemory(Destination, Length) memset((Destination), 0, (Length))

#ifndef QUIC_MAX_RANGE_ALLOC_SIZE
#define QUIC_MAX_RANGE_ALLOC_SIZE 0x100000
#endif
#define QUIC_POOL_RANGE 0
#define CXPLAT_ALLOC_NONPAGED(Size, Tag) calloc(1, (Size))
#define CXPLAT_FREE(Mem, Tag) free((void*)(Mem))
#define QuicTraceEvent(...) ((void)0)

#include "inc/quic_toeplitz.h"
#include "core/range.h"
#include "core/sliding_window_extremum.h"

#endif
