#include "main.h"
#ifdef QUIC_CLOG
#include "PartitionTest.cpp.clog.h"
#endif

extern "C"
void
MsQuicCalculatePartitionMask(
    void
    );

TEST(PartitionTest, RandomPartitionId)
{






    auto OldPartitionCount = MsQuicLib.PartitionCount;

    for (uint32_t i = 1; i <= QUIC_MAX_PARTITION_COUNT; ++i) {
        MsQuicLib.PartitionCount = (uint16_t)i;
        MsQuicCalculatePartitionMask();



        for (uint32_t j = 0; j < i; ++j) {
            uint16_t PartitionIndex = (uint16_t)j;

            for (uint32_t k = 0; k < 50; ++k) {
                uint16_t PartitionId = QuicPartitionIdCreate(PartitionIndex);
                ASSERT_EQ(PartitionIndex, QuicPartitionIdGetIndex(PartitionId));
            }
        }
    }

    MsQuicLib.PartitionCount = OldPartitionCount;
}
