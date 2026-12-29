#pragma once

#include <xtcp/stdafx.h>
#include <xtcp/buf/bufref.h>

#include <vector>

namespace xtcp {
    namespace core {
        struct GsoIov {
            const Byte* data = NULLPTR;
            UInt32      len  = 0;
        };

        struct GsoSeg {
            buf::BufRef         hdr_ref;
            std::vector<GsoIov> iovs;
            UInt32 seq = 0;
            UInt32 ack = 0;
            UInt16 flags = 0;
            UInt32 payload_len = 0;
        };

        bool GsoSegment(const buf::BufRef& packet, UInt16 mss, std::vector<GsoSeg>& out) noexcept;
    }
}
