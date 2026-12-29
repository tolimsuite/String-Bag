#include "../nest_quic_shim.h"
#ifdef QUIC_CLOG
#include "toeplitz.c.clog.h"
#endif





void
CxPlatToeplitzHashInitialize(
    _Inout_ CXPLAT_TOEPLITZ_HASH* Toeplitz
    )
{















    for (uint32_t i = 0; i < (uint32_t)Toeplitz->InputSize * NIBBLES_PER_BYTE; i++) {




        uint32_t StartByteOfKey = i / NIBBLES_PER_BYTE;

        uint32_t Word1 = ((uint32_t)Toeplitz->HashKey[StartByteOfKey] << 24) +
                         ((uint32_t)Toeplitz->HashKey[StartByteOfKey + 1] << 16) +
                         ((uint32_t)Toeplitz->HashKey[StartByteOfKey + 2] << 8) +
                          (uint32_t)Toeplitz->HashKey[StartByteOfKey + 3];






        uint32_t Word2 = Toeplitz->HashKey[StartByteOfKey + 4];

        uint32_t BaseShift = (i % NIBBLES_PER_BYTE) * BITS_PER_NIBBLE;






        uint32_t Signature1 = (Word1 << BaseShift) | (Word2 >> (8 * sizeof(uint8_t) - BaseShift));
        BaseShift ++;
        uint32_t Signature2 = (Word1 << BaseShift) | (Word2 >> (8 * sizeof(uint8_t) - BaseShift));
        BaseShift ++;
        uint32_t Signature3 = (Word1 << BaseShift) | (Word2 >> (8 * sizeof(uint8_t) - BaseShift));
        BaseShift ++;
        uint32_t Signature4 = (Word1 << BaseShift) | (Word2 >> (8 * sizeof(uint8_t) - BaseShift));

        for (uint32_t j = 0; j < CXPLAT_TOEPLITZ_LOOKUP_TABLE_SIZE; j++) {

            Toeplitz->LookupTableArray[i].Table[j] = 0;
            if (j & 0x1) {
                Toeplitz->LookupTableArray[i].Table[j] ^= Signature4;
            }

            if (j & 0x2) {
                Toeplitz->LookupTableArray[i].Table[j] ^= Signature3;
            }

            if (j & 0x4) {
                Toeplitz->LookupTableArray[i].Table[j] ^= Signature2;
            }

            if (j & 0x8) {
                Toeplitz->LookupTableArray[i].Table[j] ^= Signature1;
            }
        }
    }
}






uint32_t
CxPlatToeplitzHashCompute(
    _In_ const CXPLAT_TOEPLITZ_HASH* Toeplitz,
    _In_reads_(HashInputLength)
        const uint8_t* HashInput,
    _In_ uint32_t HashInputLength,
    _In_ uint32_t HashInputOffset
    )
{



    uint32_t BaseOffset = HashInputOffset * NIBBLES_PER_BYTE;
    uint32_t Result = 0;

    CXPLAT_DBG_ASSERT(HashInputLength + HashInputOffset <= (uint32_t)Toeplitz->InputSize);

    CXPLAT_DBG_ASSERT(
        (BaseOffset + HashInputLength * NIBBLES_PER_BYTE) <= (uint32_t)(Toeplitz->InputSize * NIBBLES_PER_BYTE));

    for (uint32_t i = 0; i < HashInputLength; i++) {
        Result ^= Toeplitz->LookupTableArray[BaseOffset].Table[(HashInput[i] >> 4) & 0xf];
        BaseOffset++;
        Result ^= Toeplitz->LookupTableArray[BaseOffset].Table[HashInput[i] & 0xf];
        BaseOffset++;
    }

    return Result;
}
