#pragma once

#include <xtcp/ndi.h>

#include <deque>
#include <mutex>

namespace xtcp {
    namespace ndi {
        class ManualBackend final : public Backend {
        public:





            ManualBackend() = default;
            virtual ~ManualBackend() noexcept;

            ManualBackend(const ManualBackend&) = delete;
            ManualBackend& operator=(const ManualBackend&) = delete;

            void Inject(const Byte* data, UInt32 len, UInt16 eth_type) noexcept;
            void Inject(Packet&& packet) noexcept;
            UInt32 PollTx(Byte* out) noexcept;
            UInt32 PollTxBatch(Byte* out, UInt32 out_cap, UInt32* lens, UInt32 max_packets) noexcept;
            UInt64 TxPending() const noexcept;
            void SetTxQueueCap(UInt32 cap) noexcept;

        public:
            virtual bool Tx(Packet&& packet) noexcept override;
            virtual UInt32 TxBatch(Packet* packets, UInt32 count) noexcept override;
            virtual void SetRxHandler(RxHandler handler) noexcept override;
            virtual BackendCaps Caps() const noexcept override { return kCapNone; }

        private:
            static constexpr UInt32 kDefaultTxQueueMax = 1u << 20;

            void BoundedEnqueue(Packet&& packet) noexcept;
            RxHandler               rx_handler_;
            std::deque<Packet>      tx_queue_;
            UInt32                  tx_queue_max_ = kDefaultTxQueueMax;
            mutable std::mutex      syncobj_;
        };
    }
}
