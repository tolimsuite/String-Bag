#include "nest.h"

const char* nest_version(void)
{
    return NEST_VERSION_STRING;
}

const char* nest_kcp_impl_version(void)
{
    return "ikcp (kcp-io 0.0.7 C core)";
}
