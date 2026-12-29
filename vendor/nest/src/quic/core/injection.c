#ifdef QUIC_FUZZER

#include "precomp.h"

#include "msquic_fuzz.h"
#ifdef QUIC_CLOG
#include "injection.c.clog.h"
#endif

__declspec(noinline)
void
QuicFuzzInjectHook(
    _Inout_ QUIC_PACKET_BUILDER *Builder
    )
{





   CXPLAT_CPUID(0x7b3c3639, 0, 0, 0, 0);

#pragma warning(push)
#pragma warning(disable:26007)

   if (MsQuicFuzzerContext.InjectCallback) {
      MsQuicFuzzerContext.InjectCallback(
         MsQuicFuzzerContext.CallbackContext,
         Builder->Datagram->Buffer,
         Builder->Datagram->Length,
         Builder->HeaderLength,
         &Builder->Datagram->Buffer,
         &Builder->DatagramLength);

      Builder->Datagram->Length = Builder->DatagramLength;
   }

#pragma warning(pop)
}

#endif
