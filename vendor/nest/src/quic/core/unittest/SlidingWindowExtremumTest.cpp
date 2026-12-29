#include "main.h"
#ifdef QUIC_CLOG
#include "SlidingWindowExtremumTest.cpp.clog.h"
#endif

TEST(SlidingWindowExtremumTest, EmptyWindow)
{
    const int kWindowCapacity = 3;
    QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY Entries[kWindowCapacity];
    QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY Extremum;
    QUIC_SLIDING_WINDOW_EXTREMUM Window = QuicSlidingWindowExtremumInitialize(100, kWindowCapacity, Entries);


    QUIC_STATUS Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_NOT_FOUND, Status);


    QuicSlidingWindowExtremumUpdateMin(&Window, 100, 100);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);


    QuicSlidingWindowExtremumReset(&Window);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_NOT_FOUND, Status);
}

TEST(SlidingWindowExtremumTest, SlidingWindowMinima)
{
    const int kWindowCapacity = 3;
    QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY Entries[kWindowCapacity];
    QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY Extremum;
    QUIC_SLIDING_WINDOW_EXTREMUM Window = QuicSlidingWindowExtremumInitialize(100, kWindowCapacity, Entries);

    QUIC_STATUS Status = QUIC_STATUS_SUCCESS;


    QuicSlidingWindowExtremumUpdateMin(&Window, 200, 200);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(200, Extremum.Value);
    ASSERT_EQ(200, Extremum.Time);


    QuicSlidingWindowExtremumUpdateMin(&Window, 0, 0);
    QuicSlidingWindowExtremumUpdateMin(&Window, 1000, 0);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(200, Extremum.Value);
    ASSERT_EQ(200, Extremum.Time);


    QuicSlidingWindowExtremumUpdateMin(&Window, 201, 200);
    QuicSlidingWindowExtremumUpdateMin(&Window, 202, 201);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(200, Extremum.Value);
    ASSERT_EQ(200, Extremum.Time);



    QuicSlidingWindowExtremumUpdateMin(&Window, 1000, 202);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(200, Extremum.Value);
    ASSERT_EQ(200, Extremum.Time);



    QuicSlidingWindowExtremumUpdateMin(&Window, 1000, 301);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(202, Extremum.Value);
    ASSERT_EQ(201, Extremum.Time);



    QuicSlidingWindowExtremumUpdateMin(&Window, 1, 302);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(1, Extremum.Value);
    ASSERT_EQ(302, Extremum.Time);



    QuicSlidingWindowExtremumUpdateMin(&Window, 1, 302);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(1, Extremum.Value);
    ASSERT_EQ(302, Extremum.Time);
}

TEST(SlidingWindowExtremumTest, SlidingWindowMaxima)
{
    const int kWindowCapacity = 3;
    QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY Entries[kWindowCapacity];
    QUIC_SLIDING_WINDOW_EXTREMUM_ENTRY Extremum;
    QUIC_SLIDING_WINDOW_EXTREMUM Window = QuicSlidingWindowExtremumInitialize(100, kWindowCapacity, Entries);

    QUIC_STATUS Status = QUIC_STATUS_SUCCESS;


    QuicSlidingWindowExtremumUpdateMax(&Window, 200, 200);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(200, Extremum.Value);
    ASSERT_EQ(200, Extremum.Time);


    QuicSlidingWindowExtremumUpdateMax(&Window, 0, 0);
    QuicSlidingWindowExtremumUpdateMax(&Window, 1000, 0);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(200, Extremum.Value);
    ASSERT_EQ(200, Extremum.Time);


    QuicSlidingWindowExtremumUpdateMax(&Window, 199, 200);
    QuicSlidingWindowExtremumUpdateMax(&Window, 198, 201);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(200, Extremum.Value);
    ASSERT_EQ(200, Extremum.Time);



    QuicSlidingWindowExtremumUpdateMax(&Window, 0, 202);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(200, Extremum.Value);
    ASSERT_EQ(200, Extremum.Time);



    QuicSlidingWindowExtremumUpdateMax(&Window, 0, 301);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(198, Extremum.Value);
    ASSERT_EQ(201, Extremum.Time);



    QuicSlidingWindowExtremumUpdateMax(&Window, 1000, 302);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(1000, Extremum.Value);
    ASSERT_EQ(302, Extremum.Time);



    QuicSlidingWindowExtremumUpdateMax(&Window, 1000, 302);
    Status = QuicSlidingWindowExtremumGet(&Window, &Extremum);
    ASSERT_EQ(QUIC_STATUS_SUCCESS, Status);
    ASSERT_EQ(1000, Extremum.Value);
    ASSERT_EQ(302, Extremum.Time);
}
