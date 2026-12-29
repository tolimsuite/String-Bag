#include <xtcp/core/stack.h>
#include <xtcp/core/gso.h>
#include <xtcp/cc/cc.h>

#include <chrono>

namespace xtcp {
    namespace {
        constexpr UInt16 kIpv4 = 0x0800;
        constexpr UInt16 kIpv6 = 0x86DD;
        constexpr UInt64 kShardMask = 0x00FFFFFFFFFFFFFFull;







        constexpr UInt32 kTxBatchMax = 64;







        template <typename ConnMap>
        inline UInt64 AllocConnId(std::atomic<UInt64>& next_id, UInt64 shard_bits,
                                  ConnMap& conns) noexcept {
            for (UInt32 attempt = 0; attempt < 64; ++attempt) {
                const UInt64 cand = shard_bits | (++next_id & kShardMask);
                if (0 != cand && conns.end() == conns.find(cand)) {
                    return cand;
                }
            }
            return 0;
        }

        inline UInt64 GetTickUs() noexcept {
            return static_cast<UInt64>(
                std::chrono::duration_cast<std::chrono::microseconds>(
                    std::chrono::steady_clock::now().time_since_epoch()).count());
        }









        inline UInt16 TcpFlagsOf(const Byte* data, UInt32 len) noexcept {
            if (NULLPTR == data || 40 > len) {
                return 0;
            }
        const Byte version = static_cast<Byte>(data[0] >> 4);
            UInt32 ip_hdr_len = 0;
            if (4 == version) {
                core::Ip4Hdr ip;
                if (!core::ParseIp4(data, len, ip)) {
                    return 0;
                }
                ip_hdr_len = ip.payload_off;
            } else if (6 == version) {
                core::Ip6Hdr ip;
                if (!core::ParseIp6(data, len, ip)) {
                    return 0;
                }
                ip_hdr_len = ip.payload_off;
            } else {
                return 0;
            }
            if (len <= ip_hdr_len + 20) {
                return 0;
            }
            core::TcpHdr tcp;
            if (!core::ParseTcp(data + ip_hdr_len, len - ip_hdr_len, tcp)) {
                return 0;
            }
            return tcp.flags;
        }

#ifdef XTCP_CHECKSUM_VALIDATE



        inline UInt16 ChecksumCombine(UInt16 a, UInt16 b) noexcept {
            UInt32 sum = (static_cast<UInt32>(~a) & 0xFFFF) + (static_cast<UInt32>(~b) & 0xFFFF);
            sum = (sum & 0xFFFF) + (sum >> 16);
            return static_cast<UInt16>(~sum & 0xFFFF);
        }




        bool VerifyIp4HeaderChecksum(const Byte* data, UInt32 hdr_len) noexcept {
            return 20 <= hdr_len && NULLPTR != data &&
                   0 == core::Checksum(data, hdr_len);
        }






        bool VerifyTcpChecksum(const core::Endpoint& src, const core::Endpoint& dst,
                               const Byte* tcp, UInt32 tcp_len) noexcept {
            if (NULLPTR == tcp || 20 > tcp_len) {
                return false;
            }
            if (6 == src.family) {
                Byte pseudo[40];
                for (UInt32 i = 0; i < 4; ++i) {
                    const UInt32 s = src.addr[i];
                    const UInt32 d = dst.addr[i];
                    pseudo[i * 4]         = static_cast<Byte>(s >> 24);
                    pseudo[i * 4 + 1]     = static_cast<Byte>(s >> 16);
                    pseudo[i * 4 + 2]     = static_cast<Byte>(s >> 8);
                    pseudo[i * 4 + 3]     = static_cast<Byte>(s & 0xFF);
                    pseudo[16 + i * 4]    = static_cast<Byte>(d >> 24);
                    pseudo[16 + i * 4 + 1] = static_cast<Byte>(d >> 16);
                    pseudo[16 + i * 4 + 2] = static_cast<Byte>(d >> 8);
                    pseudo[16 + i * 4 + 3] = static_cast<Byte>(d & 0xFF);
                }
                pseudo[32] = static_cast<Byte>(tcp_len >> 24);
                pseudo[33] = static_cast<Byte>(tcp_len >> 16);
                pseudo[34] = static_cast<Byte>(tcp_len >> 8);
                pseudo[35] = static_cast<Byte>(tcp_len & 0xFF);
                pseudo[36] = 0;
                pseudo[37] = 0;
                pseudo[38] = 0;
                pseudo[39] = 6;
                return 0 == ChecksumCombine(core::Checksum(pseudo, sizeof(pseudo)),
                                            core::Checksum(tcp, tcp_len));
            }
            Byte pseudo[12];
            pseudo[0] = static_cast<Byte>(src.addr[0] >> 24);
            pseudo[1] = static_cast<Byte>(src.addr[0] >> 16);
            pseudo[2] = static_cast<Byte>(src.addr[0] >> 8);
            pseudo[3] = static_cast<Byte>(src.addr[0] & 0xFF);
            pseudo[4] = static_cast<Byte>(dst.addr[0] >> 24);
            pseudo[5] = static_cast<Byte>(dst.addr[0] >> 16);
            pseudo[6] = static_cast<Byte>(dst.addr[0] >> 8);
            pseudo[7] = static_cast<Byte>(dst.addr[0] & 0xFF);
            pseudo[8] = 0;
            pseudo[9] = 6;
            pseudo[10] = static_cast<Byte>(tcp_len >> 8);
            pseudo[11] = static_cast<Byte>(tcp_len & 0xFF);
            return 0 == ChecksumCombine(core::Checksum(pseudo, sizeof(pseudo)),
                                        core::Checksum(tcp, tcp_len));
        }
#endif








        static inline UInt64 FinalMix(UInt64 h) noexcept {
            h ^= h >> 33;
            h *= 0xFF51AFD7ED558CCDull;
            h ^= h >> 33;
            h *= 0xC4CEB9FE1A85EC53ull;
            h ^= h >> 33;
            return h;
        }



        void SendClosedPortRst(ndi::Backend* backend, std::recursive_mutex& tx_lock,
                               const core::Endpoint& dst,
                               const core::Endpoint& src, UInt32 syn_seq) noexcept {
            if (NULLPTR == backend || (4 != dst.family && 6 != dst.family)) {
                return;
            }
            const bool v6 = (6 == dst.family);
            Byte pkt[80];
            std::memset(pkt, 0, sizeof(pkt));
            const UInt32 ip_hdr = v6 ? 40u : 20u;
            Byte* t = pkt + ip_hdr;
            if (v6) {


                pkt[0] = 0x60;
                pkt[4] = 0; pkt[5] = 20;
                pkt[6] = 6;
                pkt[7] = 64;
                for (UInt32 w = 0; w < 4; ++w) {
                    pkt[8 + w * 4] = static_cast<Byte>(dst.addr[w] >> 24);
                    pkt[9 + w * 4] = static_cast<Byte>(dst.addr[w] >> 16);
                    pkt[10 + w * 4] = static_cast<Byte>(dst.addr[w] >> 8);
                    pkt[11 + w * 4] = static_cast<Byte>(dst.addr[w] & 0xFF);
                    pkt[24 + w * 4] = static_cast<Byte>(src.addr[w] >> 24);
                    pkt[25 + w * 4] = static_cast<Byte>(src.addr[w] >> 16);
                    pkt[26 + w * 4] = static_cast<Byte>(src.addr[w] >> 8);
                    pkt[27 + w * 4] = static_cast<Byte>(src.addr[w] & 0xFF);
                }
            } else {
                pkt[0] = 0x45;
                pkt[2] = 0; pkt[3] = 40;
                pkt[8] = 64;
                pkt[9] = 6;
                pkt[12] = static_cast<Byte>(dst.addr[0] >> 24);
                pkt[13] = static_cast<Byte>(dst.addr[0] >> 16);
                pkt[14] = static_cast<Byte>(dst.addr[0] >> 8);
                pkt[15] = static_cast<Byte>(dst.addr[0] & 0xFF);
                pkt[16] = static_cast<Byte>(src.addr[0] >> 24);
                pkt[17] = static_cast<Byte>(src.addr[0] >> 16);
                pkt[18] = static_cast<Byte>(src.addr[0] >> 8);
                pkt[19] = static_cast<Byte>(src.addr[0] & 0xFF);
            }
            t[0] = static_cast<Byte>(dst.port >> 8);
            t[1] = static_cast<Byte>(dst.port & 0xFF);
            t[2] = static_cast<Byte>(src.port >> 8);
            t[3] = static_cast<Byte>(src.port & 0xFF);
            const UInt32 ack = syn_seq + 1;
            t[8] = static_cast<Byte>(ack >> 24);
            t[9] = static_cast<Byte>(ack >> 16);
            t[10] = static_cast<Byte>(ack >> 8);
            t[11] = static_cast<Byte>(ack & 0xFF);
            t[12] = 0x50;
            t[13] = 0x14;

            if (!v6) {

                const UInt16 ip_sum = core::Checksum(pkt, 20);
                pkt[10] = static_cast<Byte>(ip_sum >> 8);
                pkt[11] = static_cast<Byte>(ip_sum & 0xFF);
            }







            Byte pseudo[64];
            std::memset(pseudo, 0, sizeof(pseudo));
            if (v6) {


                for (UInt32 w = 0; w < 4; ++w) {
                    pseudo[w * 4] = static_cast<Byte>(dst.addr[w] >> 24);
                    pseudo[w * 4 + 1] = static_cast<Byte>(dst.addr[w] >> 16);
                    pseudo[w * 4 + 2] = static_cast<Byte>(dst.addr[w] >> 8);
                    pseudo[w * 4 + 3] = static_cast<Byte>(dst.addr[w] & 0xFF);
                    pseudo[16 + w * 4] = static_cast<Byte>(src.addr[w] >> 24);
                    pseudo[17 + w * 4] = static_cast<Byte>(src.addr[w] >> 16);
                    pseudo[18 + w * 4] = static_cast<Byte>(src.addr[w] >> 8);
                    pseudo[19 + w * 4] = static_cast<Byte>(src.addr[w] & 0xFF);
                }
                pseudo[32] = 0; pseudo[33] = 0; pseudo[34] = 0; pseudo[35] = 20;
                pseudo[39] = 6;
                std::memcpy(pseudo + 40, t, 20);
            } else {
                pseudo[0] = static_cast<Byte>(dst.addr[0] >> 24);
                pseudo[1] = static_cast<Byte>(dst.addr[0] >> 16);
                pseudo[2] = static_cast<Byte>(dst.addr[0] >> 8);
                pseudo[3] = static_cast<Byte>(dst.addr[0] & 0xFF);
                pseudo[4] = static_cast<Byte>(src.addr[0] >> 24);
                pseudo[5] = static_cast<Byte>(src.addr[0] >> 16);
                pseudo[6] = static_cast<Byte>(src.addr[0] >> 8);
                pseudo[7] = static_cast<Byte>(src.addr[0] & 0xFF);
                pseudo[8] = 0x00;
                pseudo[9] = 6;
                pseudo[10] = 0x00;
                pseudo[11] = 20;
                std::memcpy(pseudo + 12, t, 20);
            }
            const UInt16 tcp_sum = core::Checksum(pseudo, v6 ? 60u : 32u);
            t[16] = static_cast<Byte>(tcp_sum >> 8);
            t[17] = static_cast<Byte>(tcp_sum & 0xFF);

            ndi::Packet out;
            out.data = pkt;
            out.len = v6 ? 60u : 40u;
            out.eth_type = v6 ? kIpv6 : kIpv4;





            {
                std::lock_guard<std::recursive_mutex> tx_scope(tx_lock);
                backend->Tx(std::move(out));
            }
        }


        inline bool AddrEqual(const core::Endpoint& a, const core::Endpoint& b) noexcept {
            const UInt32 words = (6 == a.family) ? 4 : 1;
            for (UInt32 i = 0; i < words; ++i) {
                if (a.addr[i] != b.addr[i]) {
                    return false;
                }
            }
            return true;
        }



        inline bool AddrIsWildcard(const core::Endpoint& ep) noexcept {
            const UInt32 words = (6 == ep.family) ? 4 : 1;
            for (UInt32 i = 0; i < words; ++i) {
                if (0 != ep.addr[i]) {
                    return false;
                }
            }
            return true;
        }





        inline bool ListenerMatches(const core::Endpoint& listener,
                                    const core::Endpoint& local) noexcept {
            if (listener.family != local.family || listener.port != local.port) {
                return false;
            }
            return AddrIsWildcard(listener) || AddrEqual(listener, local);
        }
    }

    XtcpStack::XtcpStack(ndi::Backend* backend) noexcept
        : backend_(backend), ipfrag_(30000000, 4096) {
        cc::RegisterBuiltinCc();
        qdisc::RegisterFqDefault();





        shards_.reset(new (std::nothrow) Shard[kShardCount]);
        if (NULLPTR != shards_.get()) {
            for (UInt32 i = 0; i < kShardCount; ++i) {
                shards_[i].FlowInit(256);
            }
        }
        if (NULLPTR != backend_) {
            caps_ = backend_->Caps();
            backend_->SetRxHandler([this](ndi::Packet&& packet) noexcept {
                if (NULLPTR == packet.data || 0 == packet.len) {
                    return;
                }
                if (!packet.owned.IsEmpty()) {




                    if (packet.len > packet.owned.Capacity()) {
                        return;
                    }
                    packet.owned.SetLen(packet.len);
                    OnPacket(std::move(packet.owned));
                    return;
                }

                buf::BufRef buf = buf::BufRef::Acquire(packet.len);
                if (!buf.IsEmpty()) {
                    std::memcpy(buf.Data(), packet.data, packet.len);
                    buf.SetLen(packet.len);
                    OnPacket(std::move(buf));
                }
            });
        }
    }

        XtcpStack::~XtcpStack() noexcept {








            for (UInt32 i = 0; i < kShardCount; ++i) {
                Shard* s = &shards_[i];
                if (NULLPTR == s) {
                    continue;
                }
                std::lock_guard<std::recursive_mutex> scope(s->syncobj_);
                for (auto& kv : s->mimt_flows_) {
                    if (kv.second) {
                        kv.second->Close();
                    }
                }
                s->mimt_flows_.clear();
            }
        }

    XtcpStack::Shard* XtcpStack::ShardOf(const core::FlowKey& key) noexcept {







        const UInt64 v = FinalMix(core::scheduler_hash::HashFlowKey(key));
        return shards_.get() + (static_cast<UInt32>(v) % kShardCount);
    }

    XtcpStack::Shard* XtcpStack::ShardOf(UInt64 conn_id) const noexcept {




        const UInt32 idx = static_cast<UInt32>(conn_id >> 56) % kShardCount;
        return shards_.get() + idx;
    }

    core::FlowKey XtcpStack::KeyOf(const core::Endpoint& local, const core::Endpoint& remote) const noexcept {
        core::FlowKey key;
        key.addr_family = local.family;
        for (UInt32 i = 0; i < 4; ++i) {
            key.saddr[i] = local.addr[i];
            key.daddr[i] = remote.addr[i];
        }
        key.sport = local.port;
        key.dport = remote.port;
        return key;
    }

        bool XtcpStack::LookupListenerMd5Key(const core::Endpoint& dst, Byte* out_key, UInt32* out_len) const noexcept {
            if (NULLPTR == out_key || NULLPTR == out_len) {
                return false;
            }
            *out_len = 0;
            const UInt64 h = EndpointKey(dst);
            auto it = listener_md5_.find(h);
            if (it == listener_md5_.end()) {




                for (const core::Endpoint& ep : listeners_) {
                    if (ep.family != dst.family || ep.port != dst.port || !AddrIsWildcard(ep)) {
                        continue;
                    }
                    const UInt64 wh = EndpointKey(ep);
                    auto wit = listener_md5_.find(wh);
                    if (wit != listener_md5_.end() && 0 < listener_md5_len_.at(wh)) {
                        const UInt32 n = listener_md5_len_.at(wh);
                        std::memcpy(out_key, wit->second.data(), n);
                        *out_len = n;
                        return true;
                    }
                }
                return false;
            }
            const UInt32 n = listener_md5_len_.at(h);
            if (0 == n) {
                return false;
            }
            std::memcpy(out_key, it->second.data(), n);
            *out_len = n;
            return true;
        }

        bool XtcpStack::IsListening(const core::Endpoint& local) const noexcept {
        std::lock_guard<std::recursive_mutex> scope(syncobj_);
        for (const core::Endpoint& listener : listeners_) {
            if (ListenerMatches(listener, local)) {
                return true;
            }
        }
        return false;
    }

    void XtcpStack::Emit(UInt64 conn_id, ConnEntry* conn, buf::BufRef&& packet) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        EmitLocked(conn_id, conn, std::move(packet));
    }

    void XtcpStack::EmitLocked(UInt64 conn_id, ConnEntry* conn, buf::BufRef&& packet) noexcept {





        Shard* shard = ShardOf(conn_id);
        if (NULLPTR == backend_ || packet.IsEmpty()) {
            return;
        }









        std::atomic<UInt64>& tx_cnt = tx_count_[(static_cast<UInt32>(conn_id >> 56)) % kShardCount];
        if (NULLPTR == conn) {
            return;
        }
        const UInt16 eth_type = (6 == (packet.Data()[0] >> 4)) ? kIpv6 : kIpv4;
        const UInt16 mss = (NULLPTR != conn->conn) ? conn->conn->PeerMss() : 1460;




        const bool signed_conn = (NULLPTR != conn->conn) && conn->conn->Md5Enabled();





        const ndi::BackendCaps caps = caps_;
        if (0 != (caps & ndi::kCapTsoTx) && !signed_conn && NULLPTR == tx_qdisc_) {











            ndi::Packet out;
            out.data = packet.Data();
            out.len = packet.Len();
            out.eth_type = eth_type;
            out.owned = std::move(packet);
            tx_cnt.fetch_add(1, std::memory_order_relaxed);
            EmitOrRetry(*shard, std::move(out));
            return;
        }
        const UInt32 gso_threshold = static_cast<UInt32>(mss) + ((kIpv6 == eth_type) ? 60 : 40);





        if (packet.Len() > gso_threshold && !signed_conn &&
            0 == (TcpFlagsOf(packet.Data(), packet.Len()) & static_cast<UInt16>(core::kFlagSyn | core::kFlagRst))) {


            std::vector<core::GsoSeg> segs;
            if (core::GsoSegment(packet, mss, segs) && !segs.empty()) {




                const bool has_qdisc = (NULLPTR != tx_qdisc_ && NULLPTR != tx_qdisc_->ops &&
                                        NULLPTR != tx_qdisc_->ops->enqueue && NULLPTR != tx_qdisc_->ops->dequeue);
                ndi::Packet batch[kTxBatchMax];
                UInt32 batch_count = 0;
                auto FlushBatch = [&]() noexcept {
                    if (0 < batch_count) {
                        UInt32 accepted = 0;
                        {
                            std::lock_guard<std::recursive_mutex> scope(backend_tx_mutex_);
                            accepted = backend_->TxBatch(batch, batch_count);
                        }



                    RetryBatch(*shard, batch, accepted, batch_count);
                        batch_count = 0;
                    }
                };
                for (core::GsoSeg& seg : segs) {
                    UInt32 total = 0;
                    for (const core::GsoIov& iov : seg.iovs) {
                        total += iov.len;
                    }
                    buf::BufRef buf = buf::BufRef::Acquire(total);
                    if (buf.IsEmpty()) {






                        FlushBatch();
                        SendOne(conn_id, conn, eth_type, std::move(packet));
                        return;
                    }
                    UInt32 off = 0;
                    for (const core::GsoIov& iov : seg.iovs) {
                        std::memcpy(buf.Data() + off, iov.data, iov.len);
                        off += iov.len;
                    }
                    buf.SetLen(total);
                    if (has_qdisc) {
                        SendOne(conn_id, conn, eth_type, std::move(buf));
                    } else {







#if defined(_MSC_VER)
#pragma warning(push)
#pragma warning(disable : 6385)
#endif
                        ndi::Packet& out = batch[batch_count];
#if defined(_MSC_VER)
#pragma warning(pop)
#endif
                        out.data = buf.Data();
                        out.len = buf.Len();
                        out.eth_type = eth_type;
                        out.owned = std::move(buf);
                        ++batch_count;
                        tx_cnt.fetch_add(1, std::memory_order_relaxed);
                        if (kTxBatchMax == batch_count) {
                            FlushBatch();
                        }
                    }
                }
                FlushBatch();
                return;
            }


        }
        SendOne(conn_id, conn, eth_type, std::move(packet));
    }

    void XtcpStack::SendOne(UInt64 conn_id, ConnEntry* conn, UInt16 eth_type, buf::BufRef&& packet) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::atomic<UInt64>& tx_cnt = tx_count_[(static_cast<UInt32>(conn_id >> 56)) % kShardCount];


        if (NULLPTR != tx_qdisc_ && NULLPTR != tx_qdisc_->ops &&
            NULLPTR != tx_qdisc_->ops->enqueue && NULLPTR != tx_qdisc_->ops->dequeue) {















            if (NULLPTR != tx_qdisc_->ops->set_pacing_rate && NULLPTR != conn &&
                NULLPTR != conn->conn) {
                const UInt64 conn_rate = conn->conn->PacingRate();
                if (conn->qdisc_cached != tx_qdisc_ || conn->qdisc_rate_cached != conn_rate) {
                    const UInt64 flow_rate = (NULLPTR != tx_qdisc_->ops->get_pacing_rate)
                        ? tx_qdisc_->ops->get_pacing_rate(tx_qdisc_, conn_id)
                        : 0;
                    if (0 == flow_rate && 0 < conn_rate) {
                        tx_qdisc_->ops->set_pacing_rate(tx_qdisc_, conn_id, conn_rate);
                    }
                    conn->qdisc_rate_cached = conn_rate;
                    conn->qdisc_cached = tx_qdisc_;
                }
            }







            if (NULLPTR != tx_qdisc_->ops->enqueue_drain) {
                core::TimePoint next = 0;
                buf::BufRef fast;
                const int rc = tx_qdisc_->ops->enqueue_drain(
                    tx_qdisc_, conn_id, std::move(packet), GetTickUs(), &fast, &next);
                if (0 != rc) {
                    return;
                }
                if (!fast.IsEmpty()) {
                    ndi::Packet out;
                    out.data = fast.Data();
                    out.len = fast.Len();
                    out.eth_type = eth_type;
                    out.owned = std::move(fast);
                    EmitOrRetry(*shard, std::move(out));
                    tx_cnt.fetch_add(1, std::memory_order_relaxed);
                    return;
                }
                if (0 != next) {
                    qdisc_next_pacing_.store(next, std::memory_order_relaxed);
                }
                DrainTxQdisc(GetTickUs());
                tx_cnt.fetch_add(1, std::memory_order_relaxed);
                return;
            }
            if (0 == tx_qdisc_->ops->enqueue(tx_qdisc_, conn_id, std::move(packet))) {
                DrainTxQdisc(GetTickUs());
                tx_cnt.fetch_add(1, std::memory_order_relaxed);
                return;
            }










            return;
        }
        tx_cnt.fetch_add(1, std::memory_order_relaxed);
        ndi::Packet out;
        out.data = packet.Data();
        out.len = packet.Len();
        out.eth_type = eth_type;


        out.owned = std::move(packet);
        EmitOrRetry(*shard, std::move(out));
    }










        void XtcpStack::EmitOrRetry(Shard& shard, ndi::Packet&& out) noexcept {


            bool accepted = false;
            {
                std::lock_guard<std::recursive_mutex> scope(backend_tx_mutex_);
                accepted = backend_->Tx(std::move(out));
            }
            if (accepted) {
                return;
            }
            buf::BufRef ref;
            if (!out.owned.IsEmpty()) {
                ref = std::move(out.owned);
            } else if (NULLPTR != out.data && 0 < out.len) {
                ref = buf::BufRef::Acquire(out.len);
                if (!ref.IsEmpty()) {
                    std::memcpy(ref.Data(), out.data, out.len);
                    ref.SetLen(out.len);
                }
            }
            if (!ref.IsEmpty() &&
                shard.tx_retry_count_.fetch_add(1, std::memory_order_relaxed) <
                    Shard::kTxRetryCap) {
                Shard::TxRetry* node = new (std::nothrow) Shard::TxRetry();
                if (NULLPTR != node) {
                    node->ref = std::move(ref);
                    node->eth_type = out.eth_type;
                    node->next = shard.tx_retry_head_.load(std::memory_order_relaxed);
                    while (!shard.tx_retry_head_.compare_exchange_weak(
                               node->next, node, std::memory_order_release,
                               std::memory_order_relaxed)) {
                    }
                } else {


                    shard.tx_retry_count_.fetch_sub(1, std::memory_order_relaxed);
                }
            }
            MarkSweep(shard);
        }






        void XtcpStack::RetryBatch(Shard& shard, ndi::Packet* packets, UInt32 from, UInt32 count) noexcept {
            for (UInt32 i = from; i < count; ++i) {
                ndi::Packet& p = packets[i];
                buf::BufRef ref;
                if (!p.owned.IsEmpty()) {
                    ref = std::move(p.owned);
                } else if (NULLPTR != p.data && 0 < p.len) {
                    ref = buf::BufRef::Acquire(p.len);
                    if (!ref.IsEmpty()) {
                        std::memcpy(ref.Data(), p.data, p.len);
                        ref.SetLen(p.len);
                    }
                }
                if (ref.IsEmpty() ||
                    shard.tx_retry_count_.fetch_add(1, std::memory_order_relaxed) >=
                        Shard::kTxRetryCap) {
                    if (!ref.IsEmpty()) {


                        shard.tx_retry_count_.fetch_sub(1, std::memory_order_relaxed);
                    }
                    continue;
                }
                Shard::TxRetry* node = new (std::nothrow) Shard::TxRetry();
                if (NULLPTR == node) {
                    shard.tx_retry_count_.fetch_sub(1, std::memory_order_relaxed);
                    continue;
                }
                node->ref = std::move(ref);
                node->eth_type = p.eth_type;
                node->next = shard.tx_retry_head_.load(std::memory_order_relaxed);
                while (!shard.tx_retry_head_.compare_exchange_weak(
                           node->next, node, std::memory_order_release,
                           std::memory_order_relaxed)) {
                }
            }
            if (from < count) {
                MarkSweep(shard);
            }
        }

    void XtcpStack::DrainTxQdisc(core::TimePoint now) noexcept {        if (NULLPTR == tx_qdisc_ || NULLPTR == tx_qdisc_->ops ||
            NULLPTR == tx_qdisc_->ops->dequeue || NULLPTR == backend_) {
            return;
        }
        qdisc_next_pacing_.store(0, std::memory_order_relaxed);




        ndi::Packet batch[kTxBatchMax];
        UInt32 batch_count = 0;
        for (;;) {
            core::TimePoint next = 0;
            buf::BufRef packet = tx_qdisc_->ops->dequeue(tx_qdisc_, now, &next);
            if (packet.IsEmpty()) {
                if (0 < batch_count) {
                    UInt32 accepted = 0;
                    {
                        std::lock_guard<std::recursive_mutex> scope(backend_tx_mutex_);
                        accepted = backend_->TxBatch(batch, batch_count);
                    }
                    RetryBatchSharded(batch, accepted, batch_count);
                    batch_count = 0;
                }
                if (0 != next) {
                    qdisc_next_pacing_.store(next, std::memory_order_relaxed);
                } else if (NULLPTR != tx_qdisc_->ops->has_backlog &&
                           tx_qdisc_->ops->has_backlog(tx_qdisc_)) {



                    qdisc_next_pacing_.store(now + 1000, std::memory_order_relaxed);
                }
                return;
            }
            ndi::Packet& out = batch[batch_count];
            out.data = packet.Data();
            out.len = packet.Len();
            out.eth_type = (6 == (packet.Data()[0] >> 4)) ? kIpv6 : kIpv4;
            out.owned = std::move(packet);
            ++batch_count;
            if (kTxBatchMax == batch_count) {
                UInt32 accepted = 0;
                {
                    std::lock_guard<std::recursive_mutex> scope(backend_tx_mutex_);
                    accepted = backend_->TxBatch(batch, batch_count);
                }
                RetryBatchSharded(batch, accepted, batch_count);
                batch_count = 0;
            }
        }
    }








    void XtcpStack::RetryBatchSharded(ndi::Packet* packets, UInt32 from, UInt32 count) noexcept {
        for (UInt32 i = from; i < count; ++i) {
            Shard* s = ShardOfPacket(packets[i]);
            if (NULLPTR == s) {
                s = shards_.get();
            }
            RetryBatch(*s, packets, i, i + 1);
        }
    }

    XtcpStack::Shard* XtcpStack::ShardOfPacket(const ndi::Packet& p) noexcept {
        core::Endpoint src, dst;
        UInt32 tcp_off = 0;
        if (4 == (p.data[0] >> 4)) {
            core::Ip4Hdr ip4;
            if (!core::ParseIp4(p.data, p.len, ip4) || 6 != ip4.proto) {
                return NULLPTR;
            }
            src.family = 4;
            src.addr[0] = ip4.src;
            dst.family = 4;
            dst.addr[0] = ip4.dst;
            tcp_off = ip4.payload_off;
        } else if (6 == (p.data[0] >> 4)) {
            core::Ip6Hdr ip6;
            if (!core::ParseIp6(p.data, p.len, ip6) || 6 != ip6.proto) {
                return NULLPTR;
            }
            src.family = 6;
            dst.family = 6;
            for (UInt32 i = 0; i < 4; ++i) {
                src.addr[i] = ip6.src[i];
                dst.addr[i] = ip6.dst[i];
            }
            tcp_off = ip6.payload_off;
        } else {
            return NULLPTR;
        }
        if (tcp_off + 20 > p.len) {
            return NULLPTR;
        }
        const Byte* t = p.data + tcp_off;
        src.port = static_cast<UInt16>((t[0] << 8) | t[1]);
        dst.port = static_cast<UInt16>((t[2] << 8) | t[3]);


        return ShardOf(KeyOf(src, dst));
    }

    bool XtcpStack::SetOption(UInt64 conn_id, options::SocketOption opt,
                              const void* value, UInt32 len) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
            return false;
        }
        MarkSweep(*shard);
        return options::SetOption(*it->second->conn, opt, value, len);
    }

    bool XtcpStack::GetOption(UInt64 conn_id, options::SocketOption opt,
                              void* out, UInt32& len) const noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
            return false;
        }
        return options::GetOption(*it->second->conn, opt, out, len);
    }

    void XtcpStack::SetKeepalive(UInt64 conn_id, UInt64 idle_us, UInt64 intvl_us, UInt32 cnt) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it != shard->conns_.end() && NULLPTR != it->second->conn) {
            MarkSweep(*shard);
            it->second->conn->SetKeepalive(idle_us, intvl_us, cnt);
        }
    }

    void XtcpStack::SetUserTimeout(UInt64 conn_id, UInt64 timeout_us) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it != shard->conns_.end() && NULLPTR != it->second->conn) {
            it->second->conn->SetUserTimeout(timeout_us);
        }
    }

    void XtcpStack::SetFinWait2Timeout(UInt64 conn_id, UInt32 us) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it != shard->conns_.end() && NULLPTR != it->second->conn) {
            MarkSweep(*shard);
            it->second->conn->SetFinWait2Timeout(us);
        }
    }

    void XtcpStack::SetMtuProbeInterval(UInt64 conn_id, UInt32 us) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it != shard->conns_.end() && NULLPTR != it->second->conn) {
            MarkSweep(*shard);
            it->second->conn->SetMtuProbeInterval(us);
        }
    }

    void XtcpStack::SetTfoCookieFor(const core::Endpoint& remote, const Byte* cookie) noexcept {
        if (NULLPTR == cookie) {
            return;
        }
        const UInt64 h = EndpointKey(remote);
        const UInt64 now = GetTickUs();
        std::lock_guard<std::recursive_mutex> scope(tfo_sync_);
        std::array<Byte, 8> buf{};
        std::memcpy(buf.data(), cookie, 8);
        tfo_cookies_[h] = {buf, now};
        if (kTfoCookieCacheMax < tfo_cookies_.size()) {

            UInt64 oldest_key = h;
            UInt64 oldest_tick = now;
            for (const auto& kv : tfo_cookies_) {
                if (kv.second.second < oldest_tick) {
                    oldest_tick = kv.second.second;
                    oldest_key = kv.first;
                }
            }
            tfo_cookies_.erase(oldest_key);
        }
    }

    bool XtcpStack::GetTfoCookieFor(const core::Endpoint& remote, Byte out[8]) const noexcept {
        const UInt64 h = EndpointKey(remote);
        std::lock_guard<std::recursive_mutex> scope(tfo_sync_);
        auto it = tfo_cookies_.find(h);
        if (it == tfo_cookies_.end()) {
            return false;
        }
        std::memcpy(out, it->second.first.data(), 8);

        it->second.second = GetTickUs();
        return true;
    }

    void XtcpStack::SetPersistInterval(UInt64 conn_id, UInt32 us) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it != shard->conns_.end() && NULLPTR != it->second->conn) {
            MarkSweep(*shard);
            it->second->conn->SetPersistInterval(us);
        }
    }

    void XtcpStack::SetMd5Key(UInt64 conn_id, const Byte* key, UInt32 len) noexcept {        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it != shard->conns_.end() && NULLPTR != it->second->conn) {
            MarkSweep(*shard);
            it->second->conn->SetMd5Key(key, len);
        }
    }

    void XtcpStack::SetMd5KeyForListener(const core::Endpoint& local, const Byte* key, UInt32 len) noexcept {
        std::lock_guard<std::recursive_mutex> scope(syncobj_);
        const UInt64 h = EndpointKey(local);
        std::array<Byte, 64> buf{};
        UInt32 n = (len > 64) ? 64 : len;
        if (NULLPTR != key && 0 < n) {
            std::memcpy(buf.data(), key, n);
        } else {
            n = 0;
        }
        listener_md5_[h] = buf;
        listener_md5_len_[h] = n;
    }

    bool XtcpStack::Listen(const core::Endpoint& local) noexcept {
        std::lock_guard<std::recursive_mutex> scope(syncobj_);



        for (const core::Endpoint& listener : listeners_) {
            if (listener.family != local.family || listener.port != local.port) {
                continue;
            }
            if (AddrIsWildcard(listener) || AddrIsWildcard(local) ||
                AddrEqual(listener, local)) {
                return false;
            }
        }
        listeners_.push_back(local);
        return true;
    }

    bool XtcpStack::StopListen(const core::Endpoint& local) noexcept {
        std::lock_guard<std::recursive_mutex> scope(syncobj_);




        for (auto it = listeners_.begin(); it != listeners_.end(); ++it) {
            if (it->family == local.family && it->port == local.port &&
                AddrEqual(*it, local)) {
                listeners_.erase(it);



                const UInt64 h = EndpointKey(local);
                listener_md5_.erase(h);
                listener_md5_len_.erase(h);
                return true;
            }
        }
        return false;
    }

    UInt64 XtcpStack::Connect(const core::Endpoint& local, const core::Endpoint& remote) noexcept {
        return ConnectWithMd5(local, remote, NULLPTR, 0);
    }

    UInt64 XtcpStack::ConnectWithTfo(const core::Endpoint& local, const core::Endpoint& remote,
                                     const Byte* data, UInt32 len) noexcept {





        if (max_conns_ <= conn_count_.fetch_add(1, std::memory_order_relaxed)) {
            conn_count_.fetch_sub(1, std::memory_order_relaxed);
            return 0;
        }
        core::Endpoint eff_local = local;
        if (0 == eff_local.port) {
            bool found = false;
            for (UInt32 attempt = 0; attempt < 4096; ++attempt) {
                const UInt16 port = next_ephemeral_.fetch_add(1, std::memory_order_relaxed);
                eff_local.port = static_cast<UInt16>(49152 + (port % 16384));
                if (IsListening(eff_local)) {
                    continue;
                }





                const core::FlowKey cand = KeyOf(eff_local, remote);
                const UInt64 cand_h = Shard::FlowHashOf(cand);
                Shard* cand_shard = &shards_[static_cast<UInt32>(cand_h % kShardCount)];
                bool in_flight = false;
                {
                    std::lock_guard<std::recursive_mutex> cscope(cand_shard->syncobj_);
                    in_flight = (NULLPTR != cand_shard->FlowFind(cand_h, cand));
                }
                if (!in_flight) {
                    found = true;
                    break;
                }
            }
            if (!found) {




                conn_count_.fetch_sub(1, std::memory_order_relaxed);
                return 0;
            }
        }
        const core::FlowKey key2 = KeyOf(eff_local, remote);
        const UInt64 fh2 = Shard::FlowHashOf(key2);
        Shard* shard = &shards_[static_cast<UInt32>(fh2 % kShardCount)];
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);









        ConnEntry* old_entry = shard->FlowFind(fh2, key2);
        if (NULLPTR != old_entry) {
            auto oit = shard->conns_.find(old_entry->id);
            const bool live = (oit != shard->conns_.end() && NULLPTR != oit->second->conn &&
                               core::TcpState::kTimeWait != oit->second->conn->State() &&
                               core::TcpState::kClosed != oit->second->conn->State());
            if (live) {
                conn_count_.fetch_sub(1, std::memory_order_relaxed);
                return 0;
            }
        }
        const UInt64 id = AllocConnId(next_id_, static_cast<UInt64>(shard - shards_.get()) << 56, shard->conns_);
        if (0 == id) {
            conn_count_.fetch_sub(1, std::memory_order_relaxed);
            return 0;
        }
        ConnEntry* entry = NULLPTR;
        core::TcpConn* tcp_conn = NULLPTR;
        if (!shard->slab_.AllocSlot(entry, tcp_conn)) {
            conn_count_.fetch_sub(1, std::memory_order_relaxed);
            return 0;
        }
        entry->id = id;
        entry->local = eff_local;
        entry->remote = remote;
        entry->key = key2;
        new (tcp_conn) core::TcpConn(
            core::TcpState::kSynSent, eff_local, remote, DeriveIss(eff_local, remote), 0,
             [this, id, e = entry](buf::BufRef&& p) { EmitLocked(id, e, std::move(p)); });
        entry->conn = tcp_conn;
        entry->conn->SetTwoMsl(two_msl_us_);
        if (0 < rcv_buf_) {
            entry->conn->SetRcvBuf(rcv_buf_);
        }
        if (0 < snd_buf_) {
            entry->conn->SetSndBuf(snd_buf_);
        }
        {
            Byte tfo_cookie[8];
            if (GetTfoCookieFor(remote, tfo_cookie)) {
                entry->conn->SetTfoCookie(tfo_cookie);
            }
            entry->conn->SetTfoCookieCallback([this, remote](const Byte* c) {
                SetTfoCookieFor(remote, c);
            });
        }
        if (!default_cc_.empty()) {
            entry->conn->SetCongestionControl(default_cc_.c_str());
        }
        entry->conn->SetEcnRequested(default_ecn_);
        entry->conn->SetNoSackPermitted(default_no_sack_);
        BindDataPath(id, *shard, entry->local, entry->remote, *entry->conn, false);
        shard->conns_[id] = entry;
        shard->FlowInsert(fh2, key2, shard->conns_[id]);

        shard->conns_[id]->conn->SendSynWithData(data, len);
        MarkSweep(*shard);
        return id;
    }

    UInt64 XtcpStack::ConnectWithMd5(const core::Endpoint& local, const core::Endpoint& remote,
                                     const Byte* key, UInt32 len) noexcept {





        if (max_conns_ <= conn_count_.fetch_add(1, std::memory_order_relaxed)) {
            conn_count_.fetch_sub(1, std::memory_order_relaxed);
            return 0;
        }
        core::Endpoint eff_local = local;
        if (0 == eff_local.port) {



            bool found = false;
            for (UInt32 attempt = 0; attempt < 4096; ++attempt) {
                const UInt16 port = next_ephemeral_.fetch_add(1, std::memory_order_relaxed);
                eff_local.port = static_cast<UInt16>(49152 + (port % 16384));
                if (IsListening(eff_local)) {
                    continue;
                }





                const core::FlowKey cand = KeyOf(eff_local, remote);
                const UInt64 cand_h = Shard::FlowHashOf(cand);
                Shard* cand_shard = &shards_[static_cast<UInt32>(cand_h % kShardCount)];
                bool in_flight = false;
                {
                    std::lock_guard<std::recursive_mutex> cscope(cand_shard->syncobj_);
                    in_flight = (NULLPTR != cand_shard->FlowFind(cand_h, cand));
                }
                if (!in_flight) {
                    found = true;
                    break;
                }
            }
            if (!found) {




                conn_count_.fetch_sub(1, std::memory_order_relaxed);
                return 0;
            }
        }
        const core::FlowKey key2 = KeyOf(eff_local, remote);
        const UInt64 fh2 = Shard::FlowHashOf(key2);
        Shard* shard = &shards_[static_cast<UInt32>(fh2 % kShardCount)];
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);









        ConnEntry* old_entry = shard->FlowFind(fh2, key2);
        if (NULLPTR != old_entry) {
            auto oit = shard->conns_.find(old_entry->id);
            const bool live = (oit != shard->conns_.end() && NULLPTR != oit->second->conn &&
                               core::TcpState::kTimeWait != oit->second->conn->State() &&
                               core::TcpState::kClosed != oit->second->conn->State());
            if (live) {
                conn_count_.fetch_sub(1, std::memory_order_relaxed);
                return 0;
            }
        }
        const UInt64 id = AllocConnId(next_id_, static_cast<UInt64>(shard - shards_.get()) << 56, shard->conns_);
        if (0 == id) {
            conn_count_.fetch_sub(1, std::memory_order_relaxed);
            return 0;
        }
        ConnEntry* entry = NULLPTR;
        core::TcpConn* tcp_conn = NULLPTR;
        if (!shard->slab_.AllocSlot(entry, tcp_conn)) {
            conn_count_.fetch_sub(1, std::memory_order_relaxed);
            return 0;
        }
        entry->id = id;
        entry->local = eff_local;
        entry->remote = remote;
        entry->key = key2;
        new (tcp_conn) core::TcpConn(
            core::TcpState::kSynSent, eff_local, remote, DeriveIss(eff_local, remote), 0,
             [this, id, e = entry](buf::BufRef&& p) { EmitLocked(id, e, std::move(p)); });
        entry->conn = tcp_conn;
        entry->conn->SetTwoMsl(two_msl_us_);
        if (0 < rcv_buf_) {
            entry->conn->SetRcvBuf(rcv_buf_);
        }
        if (0 < snd_buf_) {
            entry->conn->SetSndBuf(snd_buf_);
        }



        entry->conn->SetTsoTx(0 != (caps_ & ndi::kCapTsoTx) && NULLPTR == tx_qdisc_);


        {
            Byte tfo_cookie[8];
            if (GetTfoCookieFor(remote, tfo_cookie)) {
                entry->conn->SetTfoCookie(tfo_cookie);
            }
            entry->conn->SetTfoCookieCallback([this, remote](const Byte* c) {
                SetTfoCookieFor(remote, c);
            });
        }


        if (NULLPTR != key && 0 < len) {
            entry->conn->SetMd5Key(key, len);
        }
        if (!default_cc_.empty()) {
            entry->conn->SetCongestionControl(default_cc_.c_str());
        }
        entry->conn->SetEcnRequested(default_ecn_);
        entry->conn->SetNoSackPermitted(default_no_sack_);
        BindDataPath(id, *shard, entry->local, entry->remote, *entry->conn, false);

        shard->conns_[id] = entry;
        shard->FlowInsert(fh2, key2, shard->conns_[id]);
        shard->conns_[id]->conn->SendSyn();
        MarkSweep(*shard);
        return id;
    }

    void XtcpStack::BindDataPath(UInt64 id, Shard& shard, const core::Endpoint& local,
                                 const core::Endpoint& remote, core::TcpConn& conn,
                                 bool as_accept) noexcept {




        conn.SetStateChangeCallback([this, id](core::TcpState st) {
            if (NULLPTR != state_handler_) {
                state_handler_(id, st);
            }
        });
        conn.SetUrgentCallback([this, id]() {
            if (urgent_handler_) {
                urgent_handler_(id);
            }
        });
        conn.SetRecvHandler([this, &shard, id](const Byte* data, UInt32 len) {



            if (!shard.mimt_flows_.empty()) {
                auto it = shard.mimt_flows_.find(id);
                if (it != shard.mimt_flows_.end()) {





                    return (mimt::Result::kOk == it->second->OnData(data, len));
                }
            }
            if (NULLPTR != recv_handler_) {





                return recv_handler_(id, data, len);
            }
            return true;
        });






        bool hook = false;
        if (as_accept) {
            std::lock_guard<std::mutex> lk(mimt_hook_mutex_);
            hook = (NULLPTR != mimt_on_flow_);
            if (hook) {
                auto flow = std::make_shared<mimt::MimtFlow>();
                flow->SetOrigin(id, local, remote);
                shard.mimt_flows_[id] = flow;



                flow->SetListenerKey(EndpointKey(local));
                flow->SetWriteSink([this, id](const Byte* data, UInt32 len) {
                    Shard* s = ShardOf(id);
                    std::lock_guard<std::recursive_mutex> scope(s->syncobj_);
                    auto it = s->conns_.find(id);
                    if (it == s->conns_.end() || NULLPTR == it->second->conn) {
                        return false;
                    }
                    MarkSweep(*s);
                    return it->second->conn->SendData(data, len, GetTickUs());
                });
                mimt_on_flow_(flow);
            }
        }
    }

    bool XtcpStack::Send(UInt64 conn_id, const Byte* data, UInt32 len) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
            return false;
        }
        MarkSweep(*shard);
        return it->second->conn->SendData(data, len, GetTickUs());
    }

    bool XtcpStack::SetCongestionControl(UInt64 conn_id, const char* name) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
            return false;
        }
        MarkSweep(*shard);
        return it->second->conn->SetCongestionControl(name);
    }

    void XtcpStack::SetDefaultCongestionControl(const char* name) noexcept {
        std::lock_guard<std::recursive_mutex> scope(syncobj_);
        default_cc_ = (NULLPTR != name) ? name : "";
    }

    void XtcpStack::ConnStats(UInt64 conn_id, UInt32& inflight, UInt32& cwnd,
                              UInt32& ssthresh, UInt32& snd_wnd, UInt32& retx,
                              UInt64& rto_deadline, UInt32& dup_acks, UInt32& fast_rec,
                              UInt32& front_seq, UInt32& snd_una, UInt16& local_port,
                              UInt16& remote_port) const noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        inflight = 0;
        cwnd = 0;
        ssthresh = 0;
        snd_wnd = 0;
        retx = 0;
        rto_deadline = 0;
        dup_acks = 0;
        fast_rec = 0;
        front_seq = 0;
        snd_una = 0;
        local_port = 0;
        remote_port = 0;
        auto it = shard->conns_.find(conn_id);
        if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
            return;
        }
        inflight = it->second->conn->SndInflight();
        cwnd = it->second->conn->Cwnd();
        ssthresh = it->second->conn->Ssthresh();
        snd_wnd = it->second->conn->SndWnd();
        retx = it->second->conn->RetransmitCount();
        rto_deadline = it->second->conn->NextRetransmitTime();
        dup_acks = it->second->conn->DupAcks();
        fast_rec = it->second->conn->FastRecovery() ? 1 : 0;
        front_seq = it->second->conn->FrontSeq();
        snd_una = it->second->conn->SndUna();
        local_port = it->second->local.port;
        remote_port = it->second->remote.port;
    }

    bool XtcpStack::TfoSendSynData(UInt64 conn_id, const Byte* data, UInt32 len) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
            return false;
        }
        MarkSweep(*shard);
        return it->second->conn->SendSynWithData(data, len);
    }

    void XtcpStack::Close(UInt64 conn_id) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it != shard->conns_.end() && NULLPTR != it->second->conn) {
            MarkSweep(*shard);
            it->second->conn->Close();
        }
    }

    void XtcpStack::Abort(UInt64 conn_id) noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it != shard->conns_.end() && NULLPTR != it->second->conn) {
            MarkSweep(*shard);
            it->second->conn->Abort();
        }
    }

    UInt32 XtcpStack::PollAckTimers(UInt32 shard_index) noexcept {
        const UInt64 now = GetTickUs();
        UInt32 sent = 0;
        if (kShardCount <= shard_index) {
            return 0;
        }
        Shard& shard = shards_[shard_index];

        if (!shard.sweep_hint_.load(std::memory_order_relaxed)) {


            if (0 == shard_index) {
                if (0 < ipfrag_.SetCount()) {
                    std::lock_guard<std::recursive_mutex> ipfrag_lock(syncobj_);
                    ipfrag_.Expire(now);
                }
                const core::TimePoint qdisc_next = qdisc_next_pacing_.load(std::memory_order_relaxed);
                if (NULLPTR != tx_qdisc_ && 0 != qdisc_next && qdisc_next <= now) {
                    DrainTxQdisc(now);
                }
            }
            return sent;
        }
        std::lock_guard<std::recursive_mutex> scope(shard.syncobj_);
        shard.sweep_hint_.store(0, std::memory_order_relaxed);
        bool any_dirty = false;
        {
            Shard::TxRetry* chain = shard.tx_retry_head_.exchange(nullptr, std::memory_order_acquire);
            if (NULLPTR != chain) {
                Shard::TxRetry* fifo = NULLPTR;
                Shard::TxRetry* fifo_tail = NULLPTR;
                while (NULLPTR != chain) {
                    Shard::TxRetry* nxt = chain->next;
                    chain->next = fifo;
                    if (NULLPTR == fifo) {
                        fifo_tail = chain;
                    }
                    fifo = chain;
                    chain = nxt;
                }
                while (NULLPTR != fifo) {
                    Shard::TxRetry* nxt = fifo->next;
                    ndi::Packet out;
                    out.data = fifo->ref.Data();
                    out.len = fifo->ref.Len();
                    out.eth_type = fifo->eth_type;
                    out.owned = fifo->ref.Clone();
                    bool tx_ok = false;
                    {
                        std::lock_guard<std::recursive_mutex> tx_scope(backend_tx_mutex_);
                        tx_ok = backend_->Tx(std::move(out));
                    }
                    if (!tx_ok) {
                        fifo_tail->next = shard.tx_retry_head_.load(std::memory_order_relaxed);
                        while (!shard.tx_retry_head_.compare_exchange_weak(
                                   fifo_tail->next, fifo, std::memory_order_release,
                                   std::memory_order_relaxed)) {
                        }
                        break;
                    }
                    delete fifo;
                    shard.tx_retry_count_.fetch_sub(1, std::memory_order_relaxed);
                    fifo = nxt;
                    any_dirty = true;
                }
            }
            if (NULLPTR != shard.tx_retry_head_.load(std::memory_order_relaxed)) {
                any_dirty = true;
            }
        }
        for (auto it = shard.conns_.begin(); it != shard.conns_.end();) {
            ConnEntry* e = it->second;
            if (NULLPTR == e || NULLPTR == e->conn) {
                ++it;
                continue;
            }
            if (!e->conn->TimersDirty()) {
                ++it;
                continue;
            }
            sent += e->conn->OnPoll(now);
            any_dirty = true;
            const bool closed = (core::TcpState::kClosed == e->conn->State());
            const bool tw_done = (core::TcpState::kTimeWait == e->conn->State() &&
                                  0 != e->conn->TimeWaitDeadline() &&
                                  e->conn->TimeWaitDeadline() <= now);
            if (closed || tw_done) {
                {
                    const UInt64 fh = Shard::FlowHashOf(e->key);
                    if (shard.FlowFind(fh, e->key) == e) {
                        shard.FlowErase(fh, e->key);
                    }
                }
                auto mfit = shard.mimt_flows_.find(it->first);
                if (mfit != shard.mimt_flows_.end()) {
                    mfit->second->Close();
                    shard.mimt_flows_.erase(mfit);
                }
                if (NULLPTR != tx_qdisc_ && NULLPTR != tx_qdisc_->ops &&
                    NULLPTR != tx_qdisc_->ops->remove_flow) {
                    const int dropped = tx_qdisc_->ops->remove_flow(tx_qdisc_, it->first);
                    if (0 < dropped) {
                        std::atomic<UInt64>& txc =
                            tx_count_[(static_cast<UInt32>(it->first >> 56)) % kShardCount];
                        txc.fetch_sub(static_cast<UInt64>(dropped), std::memory_order_relaxed);
                    }
                }
                shard.slab_.FreeSlot(e);
                it = shard.conns_.erase(it);
                conn_count_.fetch_sub(1, std::memory_order_relaxed);
                continue;
            }
            ++it;
        }
        shard.sweep_hint_.fetch_or(any_dirty ? 1u : 0u, std::memory_order_relaxed);

        if (0 == shard_index) {
            if (0 < ipfrag_.SetCount()) {
                std::lock_guard<std::recursive_mutex> ipfrag_lock(syncobj_);
                ipfrag_.Expire(now);
            }
            const core::TimePoint qdisc_next = qdisc_next_pacing_.load(std::memory_order_relaxed);
            if (NULLPTR != tx_qdisc_ && 0 != qdisc_next && qdisc_next <= now) {
                DrainTxQdisc(now);
            }
        }
        return sent;
    }

    UInt32 XtcpStack::PollAckTimers() noexcept {
        const UInt64 now = GetTickUs();
        UInt32 sent = 0;
        for (UInt32 i = 0; i < kShardCount; ++i) {
            Shard& shard = shards_[i];





            if (!shard.sweep_hint_.load(std::memory_order_relaxed)) {                continue;
            }
            std::lock_guard<std::recursive_mutex> scope(shard.syncobj_);




            shard.sweep_hint_.store(0, std::memory_order_relaxed);
            bool any_dirty = false;








            Shard::TxRetry* chain = shard.tx_retry_head_.exchange(nullptr, std::memory_order_acquire);
            if (NULLPTR != chain) {
                Shard::TxRetry* fifo = NULLPTR;
                Shard::TxRetry* fifo_tail = NULLPTR;
                while (NULLPTR != chain) {
                    Shard::TxRetry* nxt = chain->next;
                    chain->next = fifo;
                    if (NULLPTR == fifo) {
                        fifo_tail = chain;
                    }
                    fifo = chain;
                    chain = nxt;
                }
                while (NULLPTR != fifo) {
                    Shard::TxRetry* nxt = fifo->next;
                    ndi::Packet out;
                    out.data = fifo->ref.Data();
                    out.len = fifo->ref.Len();
                    out.eth_type = fifo->eth_type;
                    out.owned = fifo->ref.Clone();
                    bool tx_ok = false;
                    {
                        std::lock_guard<std::recursive_mutex> tx_scope(backend_tx_mutex_);
                        tx_ok = backend_->Tx(std::move(out));
                    }
                    if (!tx_ok) {




                        fifo_tail->next = shard.tx_retry_head_.load(std::memory_order_relaxed);
                        while (!shard.tx_retry_head_.compare_exchange_weak(
                                   fifo_tail->next, fifo, std::memory_order_release,
                                   std::memory_order_relaxed)) {
                        }
                        break;
                    }
                    delete fifo;
                    shard.tx_retry_count_.fetch_sub(1, std::memory_order_relaxed);
                    fifo = nxt;
                    any_dirty = true;
                }
            }
            if (NULLPTR != shard.tx_retry_head_.load(std::memory_order_relaxed)) {
                any_dirty = true;
            }
            for (auto it = shard.conns_.begin(); it != shard.conns_.end();) {
                ConnEntry* e = it->second;
                if (NULLPTR == e || NULLPTR == e->conn) {
                    ++it;
                    continue;
                }





                if (!e->conn->TimersDirty()) {
                    ++it;
                    continue;
                }

                sent += e->conn->OnPoll(now);


                if (e->conn->TimersDirty()) {
                    any_dirty = true;
                }




                const bool closed = (core::TcpState::kClosed == e->conn->State());
                const bool tw_done = (core::TcpState::kTimeWait == e->conn->State() &&
                                      0 != e->conn->TimeWaitDeadline() &&
                                      e->conn->TimeWaitDeadline() <= now);
                if (closed || tw_done) {




                    {
                        const UInt64 fh = Shard::FlowHashOf(e->key);
                        if (shard.FlowFind(fh, e->key) == e) {
                            shard.FlowErase(fh, e->key);
                        }
                    }




                    auto mfit = shard.mimt_flows_.find(it->first);
                    if (mfit != shard.mimt_flows_.end()) {
                        mfit->second->Close();
                        shard.mimt_flows_.erase(mfit);
                    }





                    if (NULLPTR != tx_qdisc_ && NULLPTR != tx_qdisc_->ops &&
                        NULLPTR != tx_qdisc_->ops->remove_flow) {


                        const int dropped = tx_qdisc_->ops->remove_flow(tx_qdisc_, it->first);
                        if (0 < dropped) {
                            std::atomic<UInt64>& txc =
                                tx_count_[(static_cast<UInt32>(it->first >> 56)) % kShardCount];
                            txc.fetch_sub(static_cast<UInt64>(dropped), std::memory_order_relaxed);
                        }
                    }


                    shard.slab_.FreeSlot(e);
                    it = shard.conns_.erase(it);
                    conn_count_.fetch_sub(1, std::memory_order_relaxed);
                    continue;
                }
                ++it;
            }








            shard.sweep_hint_.fetch_or(any_dirty ? 1u : 0u, std::memory_order_relaxed);
        }





        if (0 < ipfrag_.SetCount()) {
            std::lock_guard<std::recursive_mutex> scope(syncobj_);
            ipfrag_.Expire(now);
        }

        const core::TimePoint qdisc_next = qdisc_next_pacing_.load(std::memory_order_relaxed);
        if (NULLPTR != tx_qdisc_ && 0 != qdisc_next && qdisc_next <= now) {
            DrainTxQdisc(now);
        }
        return sent;
    }

    UInt64 XtcpStack::ConnTimeWaitDeadline(UInt64 conn_id) const noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
            return 0;
        }
        return it->second->conn->TimeWaitDeadline();
    }

    UInt32 XtcpStack::ConnectionCount() const noexcept {
        return conn_count_.load(std::memory_order_relaxed);
    }

    UInt64 XtcpStack::FragmentsReassembled() const noexcept {
        return ipfrag_.ReassembledCount();
    }

    core::TcpState XtcpStack::ConnectionState(UInt64 conn_id) const noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
            return core::TcpState::kClosed;
        }
        return it->second->conn->State();
    }

    bool XtcpStack::ConnectionExists(UInt64 conn_id) const noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        return (it != shard->conns_.end() && NULLPTR != it->second->conn);
    }

    bool XtcpStack::GetLocalEndpoint(UInt64 conn_id, core::Endpoint& out) const noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
            return false;
        }
        out = it->second->local;
        return true;
    }

    bool XtcpStack::GetRemoteEndpoint(UInt64 conn_id, core::Endpoint& out) const noexcept {
        Shard* shard = ShardOf(conn_id);
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        auto it = shard->conns_.find(conn_id);
        if (it == shard->conns_.end() || NULLPTR == it->second->conn) {
            return false;
        }
        out = it->second->remote;
        return true;
    }

    UInt32 XtcpStack::DispatchMimt() noexcept {
        UInt32 fired = 0;
        for (UInt32 i = 0; i < kShardCount; ++i) {
            fired += DispatchMimt(i);
        }
        return fired;
    }

    UInt32 XtcpStack::DispatchMimt(UInt32 shard_index) noexcept {
        if (shard_index >= kShardCount) {
            return 0;
        }
        UInt32 fired = 0;
        Shard& shard = shards_[shard_index];
        std::lock_guard<std::recursive_mutex> scope(shard.syncobj_);
        for (auto& kv : shard.mimt_flows_) {
            fired += kv.second->Dispatch();
        }
        return fired;
    }

    void XtcpStack::OnPacket(buf::BufRef&& packet) noexcept {
        const Byte* data = packet.Data();
        UInt32 len = packet.Len();
        if (NULLPTR == data || len < 20) {
            return;
        }






        const auto ReclaimMimtFlow = [](Shard* shard, UInt64 id) noexcept {
            auto mfit = shard->mimt_flows_.find(id);
            if (mfit != shard->mimt_flows_.end()) {
                mfit->second->Close();
                shard->mimt_flows_.erase(mfit);
            }
        };






        const auto ReclaimQdiscFlow = [this](UInt64 conn_id) noexcept {
            if (NULLPTR != tx_qdisc_ && NULLPTR != tx_qdisc_->ops &&
                NULLPTR != tx_qdisc_->ops->remove_flow) {




                const int dropped = tx_qdisc_->ops->remove_flow(tx_qdisc_, conn_id);
                if (0 < dropped) {
                    std::atomic<UInt64>& txc =
                        tx_count_[(static_cast<UInt32>(conn_id >> 56)) % kShardCount];
                    txc.fetch_sub(static_cast<UInt64>(dropped), std::memory_order_relaxed);
                }
            }
        };
        const Byte version = static_cast<Byte>(data[0] >> 4);
        core::Endpoint src, dst;
        UInt32 tcp_off = 0;
#ifdef XTCP_CHECKSUM_VALIDATE
        UInt32 tcp_len = 0;
#endif
        buf::BufRef reassembled;
        core::FragKey fkey;
        core::Fragment frag;
        bool is_fragment = false;





        bool ce_marked = false;

        if (4 == version) {
            core::Ip4Hdr ip4;
            if (!core::ParseIp4(data, len, ip4)) {
                return;
            }

            ce_marked = (3 == (data[1] & 0x03));
#ifdef XTCP_CHECKSUM_VALIDATE



            if (!VerifyIp4HeaderChecksum(data, ip4.hdr_len)) {
                return;
            }
#endif
            src.family = 4;
            src.addr[0] = ip4.src;
            dst.addr[0] = ip4.dst;
            tcp_off = ip4.payload_off;
#ifdef XTCP_CHECKSUM_VALIDATE

            tcp_len = ip4.total_len - tcp_off;
#endif


            if (1 == ip4.proto) {
                core::IcmpFragNeeded icmp;
                if (core::ParseIcmpFragNeeded(data, len, icmp) && icmp.valid) {
                    core::Endpoint orig_src, orig_dst;
                    orig_src.family = icmp.family;
                    for (UInt32 i = 0; i < 4; ++i) {
                        orig_src.addr[i] = icmp.src_addr[i];
                    }
                    orig_src.port = icmp.src_port;
                    orig_dst.family = icmp.family;
                    for (UInt32 i = 0; i < 4; ++i) {
                        orig_dst.addr[i] = icmp.dst_addr[i];
                    }
                    orig_dst.port = icmp.dst_port;
                    const core::FlowKey key = KeyOf(orig_src, orig_dst);
                    const UInt64 fh = Shard::FlowHashOf(key);
                    Shard* shard = &shards_[static_cast<UInt32>(fh % kShardCount)];
                    std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
                    ConnEntry* pmtu_entry = shard->FlowFind(fh, key);
                    if (NULLPTR != pmtu_entry && NULLPTR != pmtu_entry->conn) {
                        MarkSweep(*shard);
                        pmtu_entry->conn->OnMtuReduced(icmp.mtu);
                    }
                }
                return;
            }




            if (6 != ip4.proto) {
                return;
            }




            if (6 == ip4.proto && (0 != (ip4.flags & 0x01) || 0 != ip4.frag_off)) {
                is_fragment = true;
                fkey.version = 4;
                fkey.src[0] = ip4.src;
                fkey.dst[0] = ip4.dst;
                fkey.id = ip4.id;
                fkey.proto = ip4.proto;
                frag.offset = ip4.frag_off;
                frag.more = 0 != (ip4.flags & 0x01);
                frag.data = data + ip4.payload_off;



                frag.len = static_cast<UInt32>(ip4.total_len) - ip4.payload_off;
            }
        } else if (6 == version) {
            core::Ip6Hdr ip6;
            if (!core::ParseIp6(data, len, ip6)) {
                return;
            }


            ce_marked = (3 == ((data[1] >> 4) & 0x03));
            src.family = 6;
            dst.family = 6;
            for (UInt32 i = 0; i < 4; ++i) {
                src.addr[i] = ip6.src[i];
                dst.addr[i] = ip6.dst[i];
            }
            tcp_off = ip6.payload_off;
#ifdef XTCP_CHECKSUM_VALIDATE


            tcp_len = static_cast<UInt32>(40 + ip6.payload_len) - tcp_off;
#endif




            if (6 != ip6.proto) {
                return;
            }


            if (6 == ip6.proto && (0 != ip6.frag_more || 0 != ip6.frag_off)) {
                is_fragment = true;
                fkey.version = 6;
                for (UInt32 i = 0; i < 4; ++i) {
                    fkey.src[i] = ip6.src[i];
                    fkey.dst[i] = ip6.dst[i];
                }
                fkey.id = ip6.frag_id;
                fkey.proto = ip6.proto;
                frag.offset = ip6.frag_off;
                frag.more = 0 != ip6.frag_more;
                frag.data = data + ip6.payload_off;


                frag.len = static_cast<UInt32>(40 + ip6.payload_len) - ip6.payload_off;
            }
        } else {
            return;
        }



        if (is_fragment) {
            Int32 rc = 0;
            {
                std::lock_guard<std::recursive_mutex> scope(syncobj_);
                rc = ipfrag_.Add(GetTickUs(), fkey, frag, reassembled);
            }
            if (1 != rc) {
                return;
            }
            data = reassembled.Data();
            len = reassembled.Len();
            tcp_off = 0;
#ifdef XTCP_CHECKSUM_VALIDATE
            tcp_len = len;
#endif
        }
        if (tcp_off >= len) {
            return;
        }
        core::TcpHdr tcp;
        if (!core::ParseTcp(data + tcp_off, len - tcp_off, tcp)) {
            return;
        }
#ifdef XTCP_CHECKSUM_VALIDATE





        if (!VerifyTcpChecksum(src, dst, data + tcp_off, tcp_len)) {
            return;
        }
#endif
        src.port = tcp.sport;
        dst.port = tcp.dport;




        const core::FlowKey key = KeyOf(dst, src);
        const UInt64 fh = Shard::FlowHashOf(key);
        Shard* shard = &shards_[static_cast<UInt32>(fh % kShardCount)];
        std::lock_guard<std::recursive_mutex> scope(shard->syncobj_);
        ConnEntry* routed = shard->FlowFind(fh, key);
        if (NULLPTR == routed) {






            UInt32 threshold = (0 < syncookie_threshold_) ? syncookie_threshold_ : max_conns_;
            if (threshold > max_conns_) {
                threshold = max_conns_;
            }
            if (tcp.IsSyn() && (IsListening(dst) || NULLPTR != mimt_on_flow_)) {
                if (threshold <= conn_count_.load(std::memory_order_relaxed)) {





                    std::array<Byte, 64> cookie_key{};
                    UInt32 cookie_key_len = 0;
                    {
                        std::lock_guard<std::recursive_mutex> lk(syncobj_);
                        if (LookupListenerMd5Key(dst, cookie_key.data(), &cookie_key_len)) {
                            if (!core::TcpConn::VerifyMd5Segment(cookie_key.data(), cookie_key_len, dst, src,
                                                                 const_cast<Byte*>(data + tcp_off),
                                                                 len - tcp_off)) {
                                return;
                            }
                        }
                    }









                    core::TcpOpts syn_opts;
                    Byte mss_index = 2;
                    if (core::ParseTcpOpts(data + tcp_off, len - tcp_off, tcp.hdr_len, syn_opts) &&
                        syn_opts.has_mss && 0 < syn_opts.mss) {
                        mss_index = (1460 <= syn_opts.mss) ? 0 : ((1024 <= syn_opts.mss) ? 1
                                  : ((512 <= syn_opts.mss) ? 2 : 3));
                    }
                    const UInt32 time_sec = static_cast<UInt32>(GetTickUs() / 1000000);
                    const UInt32 cookie = syncookies_.Compute(src.addr, dst.addr, src.port, dst.port,
                                                              tcp.seq, time_sec, mss_index);



                    buf::BufRef synack = core::TcpConn::BuildSynAckPacket(dst, src, cookie, tcp.seq + 1,
                                                                           syn_opts.has_wscale
                                                                               ? core::TcpConn::kWindowScaleOffer
                                                                               : 0,
                                                                           cookie_key.data(), cookie_key_len);
                    if (!synack.IsEmpty()) {
                        ndi::Packet out;
                        out.data = synack.Data();
                        out.len = synack.Len();
                        out.eth_type = kIpv4;
                        out.owned = std::move(synack);



                        tx_count_[static_cast<UInt32>(shard - shards_.get())].fetch_add(1, std::memory_order_relaxed);
                        EmitOrRetry(*shard, std::move(out));
                    }
                    return;
                }





                if (max_conns_ <= conn_count_.fetch_add(1, std::memory_order_relaxed)) {
                    conn_count_.fetch_sub(1, std::memory_order_relaxed);
                    return;
                }
                const UInt64 id = AllocConnId(next_id_, static_cast<UInt64>(shard - shards_.get()) << 56, shard->conns_);
                if (0 == id) {
                    conn_count_.fetch_sub(1, std::memory_order_relaxed);
                    return;
                }
                ConnEntry* entry = NULLPTR;
                core::TcpConn* tcp_conn = NULLPTR;
                if (!shard->slab_.AllocSlot(entry, tcp_conn)) {
                    conn_count_.fetch_sub(1, std::memory_order_relaxed);
                    return;
                }
                entry->id = id;
                entry->local = dst;
                entry->remote = src;
                entry->key = key;
                new (tcp_conn) core::TcpConn(
                    core::TcpState::kSynRcvd, dst, src, DeriveIss(dst, src), tcp.seq,
                    [this, id, e = entry](buf::BufRef&& p) { EmitLocked(id, e, std::move(p)); });
                entry->conn = tcp_conn;
                entry->conn->SetTwoMsl(two_msl_us_);
        if (0 < rcv_buf_) {
            entry->conn->SetRcvBuf(rcv_buf_);
        }
        if (0 < snd_buf_) {
            entry->conn->SetSndBuf(snd_buf_);
        }
                if (!default_cc_.empty()) {
            entry->conn->SetCongestionControl(default_cc_.c_str());
        }





                const bool client_offered_ecn =
                    (tcp.flags & (core::kFlagEce | core::kFlagCwr)) ==
                    (core::kFlagEce | core::kFlagCwr);
                entry->conn->SetEcnRequested(default_ecn_ && client_offered_ecn);
                BindDataPath(id, *shard, entry->local, entry->remote, *entry->conn, true);


                {
                    core::TcpOpts opts;
                    if (core::ParseTcpOpts(data + tcp_off, len - tcp_off, tcp.hdr_len, opts)) {
                        if (opts.has_wscale) {
                            entry->conn->SetSndWscale(opts.wscale);
                        }



                        entry->conn->SetRcvWscale(
                            opts.has_wscale ? core::TcpConn::kWindowScaleOffer : 0);
                        if (opts.has_mss) {
                            entry->conn->SetPeerMss(opts.mss);
                        } else {


                            entry->conn->SetPeerMss(536);
                        }






                        entry->conn->SetSackOk(opts.has_sack && !entry->conn->NoSackPermitted());


                        entry->conn->SetPeerTimestampsOffered(opts.has_timestamp);
                    } else {





                        entry->conn->SetPeerMss(536);
                    }
                }




                {
                    core::TcpOpts opts;
                    const bool has_opts =
                        core::ParseTcpOpts(data + tcp_off, len - tcp_off, tcp.hdr_len, opts);
                    const UInt32 early_len = len - tcp_off - tcp.hdr_len;
                    if (0 < early_len && early_len <= core::kTfoMaxEarlyData &&
                        has_opts && opts.has_tfo) {







                        bool md5_listener = false;
                        {
                            std::lock_guard<std::recursive_mutex> lk(syncobj_);
                            Byte probe[64];
                            UInt32 probe_len = 0;
                            md5_listener = LookupListenerMd5Key(dst, probe, &probe_len);
                        }
                        if (!md5_listener && entry->conn->VerifyTfoCookie(opts.tfo_cookie)) {
                            entry->conn->AcceptEarlyData(data + tcp_off + tcp.hdr_len, early_len);
                        }
                    }
                }

                {
                    std::lock_guard<std::recursive_mutex> lk(syncobj_);
                    Byte inherited[64];
                    UInt32 inherited_len = 0;
                    if (LookupListenerMd5Key(dst, inherited, &inherited_len)) {
                        entry->conn->SetMd5Key(inherited, inherited_len);



                        if (!core::TcpConn::VerifyMd5Segment(inherited, inherited_len,
                                                             dst, src,
                                                             const_cast<Byte*>(data + tcp_off),
                                                             len - tcp_off)) {
                            shard->conns_[id] = entry;
                            shard->FlowInsert(fh, key, shard->conns_[id]);
                            shard->conns_[id]->conn->Abort();
                            shard->FlowErase(fh, key);
                            ReclaimMimtFlow(shard, id);
                            ReclaimQdiscFlow(id);






                            shard->slab_.FreeSlot(entry);
                            shard->conns_.erase(id);
                            conn_count_.fetch_sub(1, std::memory_order_relaxed);
                            return;
                        }
                    }
                }
                shard->conns_[id] = entry;
                shard->FlowInsert(fh, key, shard->conns_[id]);


                if (NULLPTR != accept_handler_ &&
                    !accept_handler_(id, shard->conns_[id]->remote, shard->conns_[id]->local)) {
                    shard->conns_[id]->conn->Abort();
                    shard->FlowErase(fh, key);
                    ReclaimMimtFlow(shard, id);
                    ReclaimQdiscFlow(id);
                    shard->slab_.FreeSlot(entry);
                    shard->conns_.erase(id);
                    conn_count_.fetch_sub(1, std::memory_order_relaxed);
                    return;
                }
                shard->conns_[id]->conn->SendSynAck();
                MarkSweep(*shard);
                return;
            } else if (tcp.IsSyn()) {






                static constexpr UInt64 kClosedRstWindowUs = 1000000;
                static constexpr UInt32 kClosedRstLimit = 100;
                const core::TimePoint now = GetTickUs();
                if (now >= closed_rst_window_.load(std::memory_order_relaxed)) {
                    closed_rst_window_.store(now + kClosedRstWindowUs, std::memory_order_relaxed);
                    closed_rst_count_.store(0, std::memory_order_relaxed);
                }
                if (closed_rst_count_.load(std::memory_order_relaxed) < kClosedRstLimit) {
                    closed_rst_count_.fetch_add(1, std::memory_order_relaxed);
                    SendClosedPortRst(backend_, backend_tx_mutex_, dst, src, tcp.seq);
                }
                return;
            }


            if (tcp.IsAck() && !tcp.IsSyn()) {









                if (max_conns_ < conn_count_.fetch_add(1, std::memory_order_relaxed)) {
                    conn_count_.fetch_sub(1, std::memory_order_relaxed);
                    return;
                }
                const UInt32 time_sec = static_cast<UInt32>(GetTickUs() / 1000000);
                Byte mss_index = 0;
                if (syncookies_.Verify(tcp.ack - 1, tcp.ack,
                                       src.addr, dst.addr, src.port, dst.port,
                                       tcp.seq - 1, time_sec, 60, mss_index)) {






                    std::array<Byte, 64> rebuild_key{};
                    UInt32 rebuild_key_len = 0;
                    {
                        std::lock_guard<std::recursive_mutex> lk(syncobj_);
                        if (LookupListenerMd5Key(dst, rebuild_key.data(), &rebuild_key_len)) {
                            if (!core::TcpConn::VerifyMd5Segment(rebuild_key.data(), rebuild_key_len, dst, src,
                                                                 const_cast<Byte*>(data + tcp_off),
                                                                 len - tcp_off)) {
                                conn_count_.fetch_sub(1, std::memory_order_relaxed);
                                return;
                            }
                        }
                    }





                    static const UInt16 kCookieMss[8] = { 1460, 1024, 512, 256, 1460, 1024, 512, 256 };
                    const UInt16 mss = kCookieMss[mss_index & 0x07];
                    const UInt64 id = AllocConnId(next_id_, static_cast<UInt64>(shard - shards_.get()) << 56, shard->conns_);
                    if (0 == id) {
                        conn_count_.fetch_sub(1, std::memory_order_relaxed);
                        return;
                    }
                    ConnEntry* entry = NULLPTR;
                    core::TcpConn* tcp_conn = NULLPTR;
                    if (!shard->slab_.AllocSlot(entry, tcp_conn)) {
                        conn_count_.fetch_sub(1, std::memory_order_relaxed);
                        return;
                    }
                    entry->id = id;
                    entry->local = dst;
                    entry->remote = src;
                    entry->key = key;

                    new (tcp_conn) core::TcpConn(
                        core::TcpState::kEstablished, dst, src, tcp.ack - 1, tcp.seq - 1,
                        [this, id, e = entry](buf::BufRef&& p) { EmitLocked(id, e, std::move(p)); });
                    entry->conn = tcp_conn;
                    entry->conn->SetTwoMsl(two_msl_us_);
        if (0 < rcv_buf_) {
            entry->conn->SetRcvBuf(rcv_buf_);
        }
        if (0 < snd_buf_) {
            entry->conn->SetSndBuf(snd_buf_);
        }
                    if (0 < rebuild_key_len) {
                        entry->conn->SetMd5Key(rebuild_key.data(), rebuild_key_len);
                    }
                    if (!default_cc_.empty()) {
            entry->conn->SetCongestionControl(default_cc_.c_str());
        }
        entry->conn->SetEcnRequested(default_ecn_);
        entry->conn->SetNoSackPermitted(default_no_sack_);







                    entry->conn->SetPeerMss(mss);
                    BindDataPath(id, *shard, entry->local, entry->remote, *entry->conn, true);
                    shard->conns_[id] = entry;
                    shard->FlowInsert(fh, key, shard->conns_[id]);
                    if (NULLPTR != accept_handler_ &&
                        !accept_handler_(id, shard->conns_[id]->remote, shard->conns_[id]->local)) {
                        shard->conns_[id]->conn->Abort();
                        shard->FlowErase(fh, key);
                        ReclaimMimtFlow(shard, id);
                        ReclaimQdiscFlow(id);
                        shard->slab_.FreeSlot(entry);
                        shard->conns_.erase(id);
                        conn_count_.fetch_sub(1, std::memory_order_relaxed);
                        return;
                    }









                    MarkSweep(*shard);
                    if (ce_marked) {
                        shard->conns_[id]->conn->SetCeSeen();
                    }
                    shard->conns_[id]->conn->OnSegment(data + tcp_off, len - tcp_off, GetTickUs());
                    MarkSweep(*shard);




                    if (NULLPTR != state_handler_) {
                        state_handler_(id, shard->conns_[id]->conn->State());
                    }
                    return;
                }
                conn_count_.fetch_sub(1, std::memory_order_relaxed);
                return;
            }
            return;
        }
        ConnEntry* entry = routed;
        if (NULLPTR == entry || NULLPTR == entry->conn) {
            return;
        }
        if (0 < len && NULLPTR != data) {
            MarkSweep(*shard);
            if (ce_marked) {
                entry->conn->SetCeSeen();
            }
            entry->conn->OnSegment(data + tcp_off, len - tcp_off, GetTickUs());
        }
        if (NULLPTR != state_handler_) {
            state_handler_(entry->id, entry->conn->State());
        }
    }

    UInt32 XtcpStack::DeriveIss(const core::Endpoint& local, const core::Endpoint& remote) noexcept {









        UInt32 iss = 0x40000000;
        iss += (local.addr[0] ^ remote.addr[0]) * 131;
        iss += (local.addr[1] ^ remote.addr[1]) * 193;
        iss += static_cast<UInt32>(local.port) * 17;
        iss += static_cast<UInt32>(remote.port) * 7;
        const UInt32 t = static_cast<UInt32>((GetTickUs() >> 12) * 0x9E3779B1u);
        iss += t * 0x9E3779B1u;
        return iss;
    }
}




