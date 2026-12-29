#pragma once




#define QUIC_VERSION_VER_NEG    0x00000000U
#define QUIC_VERSION_2          0xcf43336bU
#define QUIC_VERSION_1          0x01000000U
#define QUIC_VERSION_MS_1       0x0000cdabU
#define QUIC_VERSION_DRAFT_29   0x1d0000ffU




#define QUIC_VERSION_VER_NEG_H  0x00000000U
#define QUIC_VERSION_2_H        0x6b3343cfU
#define QUIC_VERSION_1_H        0x00000001U
#define QUIC_VERSION_1_MS_H     0xabcd0000U
#define QUIC_VERSION_DRAFT_29_H 0xff00001dU




#define QUIC_VERSION_RESERVED       0x0a0a0a0aU
#define QUIC_VERSION_RESERVED_MASK  0x0f0f0f0fU




#define QUIC_VERSION_LATEST     QUIC_VERSION_1
#define QUIC_VERSION_LATEST_H   QUIC_VERSION_1_H

QUIC_INLINE
BOOLEAN
QuicIsVersionSupported(
    _In_ uint32_t Version
    )
{
    switch (Version) {
    case QUIC_VERSION_1:
    case QUIC_VERSION_DRAFT_29:
    case QUIC_VERSION_MS_1:
    case QUIC_VERSION_2:
        return TRUE;
    default:
        return FALSE;
    }
}

QUIC_INLINE
BOOLEAN
QuicIsVersionReserved(
    _In_ uint32_t Version
    )
{
    return (Version & QUIC_VERSION_RESERVED_MASK) == QUIC_VERSION_RESERVED;
}
