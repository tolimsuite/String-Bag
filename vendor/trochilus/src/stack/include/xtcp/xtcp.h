#pragma once

#define XTCP_VERSION "0.1.0"

#if !defined(NULLPTR)
#define NULLPTR nullptr
#endif

#if !defined(elif)
#define elif else if
#endif

namespace xtcp {
    inline const char* Version() noexcept { return XTCP_VERSION; }
}
