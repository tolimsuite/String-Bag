#pragma once

#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <new>
#include <utility>

#if defined(_WIN64)
#if !defined(_WIN32)
#define _WIN32 1
#endif
#endif

#if defined(_WIN32)
#if !defined(WIN32)
#define WIN32 1
#endif
#endif

#if defined(WIN32)
#if !defined(_WIN32)
#define _WIN32 1
#endif
#endif

#if defined(__linux__)
#if !defined(_LINUX)
#define _LINUX 1
#endif
#if !defined(LINUX)
#define LINUX 1
#endif
#elif defined(__APPLE__) && defined(__MACH__)
#if !defined(_MACOS)
#define _MACOS 1
#endif
#if !defined(MACOS)
#define MACOS 1
#endif
#endif

#if defined(_LINUX)
#define XTCP_LINUX 1
#endif
#if defined(_WIN32)
#define XTCP_WINDOWS 1
#endif

#if defined(__x86_64__) || defined(_M_X64) || defined(__i386__) || defined(_M_IX86)
#define XTCP_X86 1
#endif

#if defined(__aarch64__) || defined(_M_ARM64) || defined(__arm__) || defined(_M_ARM)
#define XTCP_ARM 1
#endif

#if defined(__riscv) || defined(__riscv__)
#define XTCP_RISCV 1
#endif

#if !defined(NULL)
#define NULL 0
#endif

#if !defined(NULLPTR)
#define NULLPTR nullptr
#endif

#if !defined(elif)
#define elif else if
#endif

typedef unsigned char                                          Byte;
typedef signed char                                            SByte;
typedef signed short int                                        Int16;
typedef signed int                                              Int32;
typedef signed long long                                        Int64;
typedef unsigned short int                                      UInt16;
typedef unsigned int                                            UInt32;
typedef unsigned long long                                      UInt64;
typedef double                                                  Double;
typedef float                                                   Single;
typedef bool                                                    Boolean;
typedef signed char                                             Char;

namespace xtcp {
    inline void* Malloc(UInt64 size) noexcept { return std::malloc(static_cast<size_t>(size)); }
    inline void Mfree(void* ptr) noexcept { std::free(ptr); }
}
