#pragma once

#include <xtcp/stdafx.h>

namespace xtcp {
    namespace core {
        class Syncookies {
        public:
            Syncookies() noexcept;

            UInt32 Compute(UInt32 saddr, UInt32 daddr, UInt16 sport, UInt16 dport,
                           UInt32 seq, UInt32 time_sec, Byte mss_index) noexcept;
            UInt32 Compute(const UInt32 saddr[4], const UInt32 daddr[4], UInt16 sport, UInt16 dport,
                           UInt32 seq, UInt32 time_sec, Byte mss_index) noexcept;
            bool Verify(UInt32 cookie, UInt32 ack_seq, UInt32 saddr, UInt32 daddr,
                        UInt16 sport, UInt16 dport, UInt32 seq, UInt32 time_sec,
                        UInt32 window_sec, Byte& mss_index) noexcept;
            bool Verify(UInt32 cookie, UInt32 ack_seq, const UInt32 saddr[4], const UInt32 daddr[4],
                        UInt16 sport, UInt16 dport, UInt32 seq, UInt32 time_sec,
                        UInt32 window_sec, Byte& mss_index) noexcept;

        private:
            static UInt32 FoldAddr(const UInt32 addr[4]) noexcept;
            UInt32 Hash(UInt32 saddr, UInt32 daddr, UInt16 sport, UInt16 dport,
                        UInt32 seq) const noexcept;

            UInt64 secret_[2];
        };
    }
}
