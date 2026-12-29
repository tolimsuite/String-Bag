#pragma once

#include <xtcp/stdafx.h>

namespace xtcp {
    namespace core {
        constexpr UInt32 kTfoCookieLen = 8;
        constexpr UInt32 kTfoMinCookieLen = 4;
        constexpr UInt32 kTfoMaxCookieLen = 16;
        constexpr UInt32 kTfoMaxEarlyData = 16384;

        class TfoCookie {
        public:
            TfoCookie() noexcept;

            void Generate(const UInt32 addr[4], Byte out[kTfoCookieLen]) const noexcept;
            bool Check(const UInt32 addr[4], const Byte cookie[kTfoCookieLen]) const noexcept;

        private:
            UInt64 Hash(const UInt32 addr[4], UInt64 time_disc) const noexcept;

            UInt64 secret_;
        };
    }
}
