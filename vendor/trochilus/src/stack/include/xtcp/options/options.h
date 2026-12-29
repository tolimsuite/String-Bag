#pragma once

#include <xtcp/stdafx.h>
#include <xtcp/core/tcp.h>

namespace xtcp {
    namespace options {
        enum SocketOption : Int32 {
            kTcpNodelay         = 1,
            kTcpCork            = 3,
            kTcpKeepidle        = 4,
            kTcpKeepintvl       = 5,
            kTcpKeepcnt         = 6,
            kTcpSynCnt          = 7,
            kTcpQuickack        = 12,
            kTcpMaxseg          = 2,
            kTcpFastopen        = 23,
            kTcpFastopenConnect = 30,
            kTcpUserTimeout     = 18,
            kTcpDeferAccept     = 9,
            kTcpEcn             = 64,
            kTcpNoSackPermitted = 65,
        };

        bool SetOption(core::TcpConn& conn, SocketOption opt, const void* value, UInt32 len) noexcept;
        bool GetOption(const core::TcpConn& conn, SocketOption opt, void* out, UInt32& len) noexcept;
    }
}
