#include "main.h"
#include <algorithm>





#define TEST_ALLOC_SIZE 256

static bool
IsZeroMemory(
    _In_ const uint8_t* Buffer,
    _In_ size_t Size
    )
{
    return std::all_of(Buffer, Buffer + Size, [](uint8_t b) { return b == 0; });
}








TEST(AllocTest, NonPagedAllocIsZeroInitialized)
{



    uint8_t* First =
        (uint8_t*)CXPLAT_ALLOC_NONPAGED(TEST_ALLOC_SIZE, QUIC_POOL_TEST);
    ASSERT_NE(nullptr, First);

    memset(First, 0xDE, TEST_ALLOC_SIZE);
    CXPLAT_FREE(First, QUIC_POOL_TEST);





    uint8_t* Second =
        (uint8_t*)CXPLAT_ALLOC_NONPAGED(TEST_ALLOC_SIZE, QUIC_POOL_TEST);
    ASSERT_NE(nullptr, Second);

    EXPECT_TRUE(IsZeroMemory(Second, TEST_ALLOC_SIZE))
        << "CXPLAT_ALLOC_NONPAGED returned non-zero-initialized memory. ";

    CXPLAT_FREE(Second, QUIC_POOL_TEST);
}

TEST(AllocTest, PagedAllocIsZeroInitialized)
{
    uint8_t* First =
        (uint8_t*)CXPLAT_ALLOC_PAGED(TEST_ALLOC_SIZE, QUIC_POOL_TEST);
    ASSERT_NE(nullptr, First);

    memset(First, 0xDE, TEST_ALLOC_SIZE);
    CXPLAT_FREE(First, QUIC_POOL_TEST);

    uint8_t* Second =
        (uint8_t*)CXPLAT_ALLOC_PAGED(TEST_ALLOC_SIZE, QUIC_POOL_TEST);
    ASSERT_NE(nullptr, Second);

    EXPECT_TRUE(IsZeroMemory(Second, TEST_ALLOC_SIZE))
        << "CXPLAT_ALLOC_PAGED returned non-zero-initialized memory. ";

    CXPLAT_FREE(Second, QUIC_POOL_TEST);
}






TEST(AllocTest, PoolAllocIsZeroInitializedOnReuse)
{
    CXPLAT_POOL Pool;
    CxPlatPoolInitialize(FALSE, TEST_ALLOC_SIZE, QUIC_POOL_TEST, &Pool);




    uint8_t* First = (uint8_t*)CxPlatPoolAlloc(&Pool);
    ASSERT_NE(nullptr, First);

    memset(First, 0xDE, TEST_ALLOC_SIZE);
    CxPlatPoolFree(First);






    uint8_t* Second = (uint8_t*)CxPlatPoolAlloc(&Pool);
    ASSERT_NE(nullptr, Second);

    EXPECT_TRUE(IsZeroMemory(Second, TEST_ALLOC_SIZE))
        << "CxPlatPoolAlloc returned non-zero-initialized memory on reuse. ";

    CxPlatPoolFree(Second);
    CxPlatPoolUninitialize(&Pool);
}

TEST(AllocTest, PoolAllocIsZeroInitializedFresh)
{
    CXPLAT_POOL Pool;
    CxPlatPoolInitialize(FALSE, TEST_ALLOC_SIZE, QUIC_POOL_TEST, &Pool);

    uint8_t* Mem = (uint8_t*)CxPlatPoolAlloc(&Pool);
    ASSERT_NE(nullptr, Mem);

    EXPECT_TRUE(IsZeroMemory(Mem, TEST_ALLOC_SIZE))
        << "CxPlatPoolAlloc returned non-zero-initialized memory on fresh alloc. ";

    CxPlatPoolFree(Mem);
    CxPlatPoolUninitialize(&Pool);
}
