#pragma once

#include <fcntl.h>
#include <linux/filter.h>
#include <linux/in6.h>
#include <linux/stddef.h>
#include <netinet/udp.h>




#define CXPLAT_SMALL_IO_BUFFER_SIZE         MAX_UDP_PAYLOAD_LENGTH





#define CXPLAT_LARGE_IO_BUFFER_SIZE         0xFFE3






#define CXPLAT_MAX_IO_BATCH_SIZE ((uint16_t)(CXPLAT_LARGE_IO_BUFFER_SIZE / (1280 - CXPLAT_MIN_IPV6_HEADER_SIZE - CXPLAT_UDP_HEADER_SIZE)))

#define CXPLAT_DBG_ASSERT_CMSG(CMsg, type) \
    CXPLAT_DBG_ASSERT((CMsg)->cmsg_len >= CMSG_LEN(sizeof(type)))

void
CxPlatDataPathCalculateFeatureSupport(
    _Inout_ CXPLAT_DATAPATH* Datapath
    );

QUIC_STATUS
CxPlatSocketConfigureRss(
    _In_ CXPLAT_SOCKET_CONTEXT* SocketContext,
    _In_ uint32_t SocketCount
    );

_IRQL_requires_max_(PASSIVE_LEVEL)
void
DataPathUpdatePollingIdleTimeout(
    _In_ CXPLAT_DATAPATH* Datapath,
    _In_ uint32_t PollingIdleTimeoutUs
    );

void
CxPlatSocketHandleError(
    _In_ CXPLAT_SOCKET_CONTEXT* SocketContext,
    _In_ int ErrNum
    );
