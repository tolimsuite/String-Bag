#pragma once

#include <xtcp/stdafx.h>

#include <vector>

namespace xtcp {
    namespace pcap {
        struct Record {
            UInt64  ts_sec  = 0;
            UInt64  ts_frac = 0;
            bool    nanos   = false;
            UInt16  network = 0;
            UInt32  orig_len = 0;
            std::vector<Byte> data;
        };

        bool ParsePcap(const Byte* buf, UInt32 len, std::vector<Record>& out);
    }
}
