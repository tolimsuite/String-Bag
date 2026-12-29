#pragma once

#include <xtcp/stdafx.h>
#include <xtcp/buf/bufref.h>

#include <functional>

namespace xtcp {
    namespace ndi {
        enum BackendCaps : UInt32 {
            kCapNone        = 0x0000,
            kCapTsoTx       = 0x0002,
            kCapChecksumTx  = 0x0004,
        };

        struct Packet {
            Byte*       data     = NULLPTR;
            UInt32      len      = 0;
            UInt16      eth_type = 0;
            buf::BufRef owned;
        };

        typedef std::function<void(Packet&&)> RxHandler;

        class Backend {
        public:
            virtual ~Backend() noexcept = default;
            virtual bool Tx(Packet&& packet) noexcept = 0;
            virtual UInt32 TxBatch(Packet* packets, UInt32 count) noexcept {
                UInt32 accepted = 0;
                for (UInt32 i = 0; i < count; ++i) {
                    if (!Tx(std::move(packets[i]))) {
                        break;
                    }
                    ++accepted;
                }
                return accepted;
            }
            virtual void SetRxHandler(RxHandler handler) noexcept = 0;
            virtual BackendCaps Caps() const noexcept = 0;
        };
    }
}
