#include "precomp.h"
#ifdef QUIC_CLOG
#include "timer_wheel.c.clog.h"
#endif




#define QUIC_TIMER_WHEEL_INITIAL_SLOT_COUNT     32




#define QUIC_TIMER_WHEEL_MAX_LOAD_FACTOR    32




#define TIME_TO_SLOT_INDEX(TimerWheel, TimeUs) \
    ((US_TO_MS(TimeUs) / 1000) % (TimerWheel)->SlotCount)

_IRQL_requires_max_(PASSIVE_LEVEL)
QUIC_STATUS
QuicTimerWheelInitialize(
    _Inout_ QUIC_TIMER_WHEEL* TimerWheel
    )
{
    TimerWheel->NextExpirationTime = UINT64_MAX;
    TimerWheel->ConnectionCount = 0;
    TimerWheel->NextConnection = NULL;
    TimerWheel->SlotCount = QUIC_TIMER_WHEEL_INITIAL_SLOT_COUNT;
    TimerWheel->Slots =
        CXPLAT_ALLOC_NONPAGED(QUIC_TIMER_WHEEL_INITIAL_SLOT_COUNT * sizeof(CXPLAT_LIST_ENTRY), QUIC_POOL_TIMERWHEEL);
    if (TimerWheel->Slots == NULL) {
        QuicTraceEvent(
            AllocFailure,
            "Allocation of '%s' failed. (%llu bytes)", "timerwheel slots",
            QUIC_TIMER_WHEEL_INITIAL_SLOT_COUNT * sizeof(CXPLAT_LIST_ENTRY));
        return QUIC_STATUS_OUT_OF_MEMORY;
    }

    for (uint32_t i = 0; i < TimerWheel->SlotCount; ++i) {
        CxPlatListInitializeHead(&TimerWheel->Slots[i]);
    }

    return QUIC_STATUS_SUCCESS;
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicTimerWheelUninitialize(
    _Inout_ QUIC_TIMER_WHEEL* TimerWheel
    )
{
    if (TimerWheel->Slots != NULL) {
        for (uint32_t i = 0; i < TimerWheel->SlotCount; ++i) {
            CXPLAT_LIST_ENTRY* ListHead = &TimerWheel->Slots[i];
            CXPLAT_LIST_ENTRY* Entry = ListHead->Flink;
            while (Entry != ListHead) {
                QUIC_CONNECTION* Connection =
                    CXPLAT_CONTAINING_RECORD(Entry, QUIC_CONNECTION, TimerLink);
                QuicTraceLogConnWarning(
                    StillInTimerWheel,
                    Connection,
                    "Still in timer wheel! Connection was likely leaked!");
                CXPLAT_DBG_ASSERT(!Connection);
                Entry = Entry->Flink;
            }
            CXPLAT_TEL_ASSERT(CxPlatListIsEmpty(&TimerWheel->Slots[i]));
        }
        CXPLAT_TEL_ASSERT(TimerWheel->ConnectionCount == 0);
        CXPLAT_TEL_ASSERT(TimerWheel->NextConnection == NULL);
        CXPLAT_TEL_ASSERT(TimerWheel->NextExpirationTime == UINT64_MAX);

        CXPLAT_FREE(TimerWheel->Slots, QUIC_POOL_TIMERWHEEL);
    }
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicTimerWheelResize(
    _Inout_ QUIC_TIMER_WHEEL* TimerWheel
    )
{
    uint32_t NewSlotCount = TimerWheel->SlotCount * 2;
    if (NewSlotCount <= TimerWheel->SlotCount) {



        return;
    }

    CXPLAT_LIST_ENTRY* NewSlots =
        CXPLAT_ALLOC_NONPAGED(NewSlotCount * sizeof(CXPLAT_LIST_ENTRY), QUIC_POOL_TIMERWHEEL);
    if (NewSlots == NULL) {
        QuicTraceEvent(
            AllocFailure,
            "Allocation of '%s' failed. (%llu bytes)", "timerwheel slots (realloc)",
            NewSlotCount * sizeof(CXPLAT_LIST_ENTRY));
        return;
    }

    QuicTraceLogVerbose(
        TimerWheelResize,
        "[time][%p] Resizing timer wheel (new slot count = %u).",
        TimerWheel,
        NewSlotCount);

    for (uint32_t i = 0; i < NewSlotCount; ++i) {
        CxPlatListInitializeHead(&NewSlots[i]);
    }

    uint32_t OldSlotCount = TimerWheel->SlotCount;
    CXPLAT_LIST_ENTRY* OldSlots = TimerWheel->Slots;

    TimerWheel->SlotCount = NewSlotCount;
    TimerWheel->Slots = NewSlots;

    for (uint32_t i = 0; i < OldSlotCount; ++i) {




        while (!CxPlatListIsEmpty(&OldSlots[i])) {
            QUIC_CONNECTION* Connection =
                CXPLAT_CONTAINING_RECORD(
                    CxPlatListRemoveHead(&OldSlots[i]),
                    QUIC_CONNECTION,
                    TimerLink);
            uint64_t ExpirationTime = Connection->EarliestExpirationTime;
            CXPLAT_DBG_ASSERT(TimerWheel->SlotCount != 0);
            uint32_t SlotIndex = TIME_TO_SLOT_INDEX(TimerWheel, ExpirationTime);






            CXPLAT_LIST_ENTRY* ListHead = &TimerWheel->Slots[SlotIndex];
            CXPLAT_LIST_ENTRY* Entry = ListHead->Blink;

            while (Entry != ListHead) {
                QUIC_CONNECTION* ConnectionEntry =
                    CXPLAT_CONTAINING_RECORD(Entry, QUIC_CONNECTION, TimerLink);
                uint64_t EntryExpirationTime = ConnectionEntry->EarliestExpirationTime;

                if (ExpirationTime > EntryExpirationTime) {
                    break;
                }

                Entry = Entry->Blink;
            }




            CxPlatListInsertHead(Entry, &Connection->TimerLink);
        }
    }
    CXPLAT_FREE(OldSlots, QUIC_POOL_TIMERWHEEL);
}





_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicTimerWheelUpdate(
    _Inout_ QUIC_TIMER_WHEEL* TimerWheel
    )
{
    TimerWheel->NextExpirationTime = UINT64_MAX;
    TimerWheel->NextConnection = NULL;





    for (uint32_t i = 0; i < TimerWheel->SlotCount; ++i) {
        if (!CxPlatListIsEmpty(&TimerWheel->Slots[i])) {
            QUIC_CONNECTION* ConnectionEntry =
                CXPLAT_CONTAINING_RECORD(
                    TimerWheel->Slots[i].Flink,
                    QUIC_CONNECTION,
                    TimerLink);
            uint64_t EntryExpirationTime = ConnectionEntry->EarliestExpirationTime;
            if (EntryExpirationTime < TimerWheel->NextExpirationTime) {
                TimerWheel->NextExpirationTime = EntryExpirationTime;
                TimerWheel->NextConnection = ConnectionEntry;
            }
        }
    }

    if (TimerWheel->NextConnection == NULL) {
        QuicTraceLogVerbose(
            TimerWheelNextExpirationNull,
            "[time][%p] Next Expiration = {NULL}.",
            TimerWheel);
    } else {
        QuicTraceLogVerbose(
            TimerWheelNextExpiration,
            "[time][%p] Next Expiration = {%llu, %p}.",
            TimerWheel,
            TimerWheel->NextExpirationTime,
            TimerWheel->NextConnection);
    }
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicTimerWheelRemoveConnection(
    _Inout_ QUIC_TIMER_WHEEL* TimerWheel,
    _Inout_ QUIC_CONNECTION* Connection
    )
{
    if (Connection->TimerLink.Flink != NULL) {




        QuicTraceLogVerbose(
            TimerWheelRemoveConnection,
            "[time][%p] Removing Connection %p.",
            TimerWheel,
            Connection);
        CxPlatListEntryRemove(&Connection->TimerLink);
        Connection->TimerLink.Flink = NULL;
        TimerWheel->ConnectionCount--;

        if (Connection == TimerWheel->NextConnection) {
            QuicTimerWheelUpdate(TimerWheel);
        }

        QuicConnRelease(Connection, QUIC_CONN_REF_TIMER_WHEEL);
    }
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicTimerWheelUpdateConnection(
    _Inout_ QUIC_TIMER_WHEEL* TimerWheel,
    _Inout_ QUIC_CONNECTION* Connection
    )
{
    uint64_t ExpirationTime = Connection->EarliestExpirationTime;

    if (Connection->TimerLink.Flink != NULL) {



        CxPlatListEntryRemove(&Connection->TimerLink);

        if (ExpirationTime == UINT64_MAX || Connection->State.ShutdownComplete) {



            Connection->TimerLink.Flink = NULL;
            QuicTraceLogVerbose(
                TimerWheelRemoveConnection,
                "[time][%p] Removing Connection %p.",
                TimerWheel,
                Connection);

            if (Connection == TimerWheel->NextConnection) {
                QuicTimerWheelUpdate(TimerWheel);
            }

            QuicConnRelease(Connection, QUIC_CONN_REF_TIMER_WHEEL);
            TimerWheel->ConnectionCount--;
            return;
        }

    } else if (ExpirationTime != UINT64_MAX && !Connection->State.ShutdownComplete) {



        TimerWheel->ConnectionCount++;
        QuicConnAddRef(Connection, QUIC_CONN_REF_TIMER_WHEEL);

    } else {
        return;
    }





    CXPLAT_DBG_ASSERT(ExpirationTime != UINT64_MAX);
    CXPLAT_DBG_ASSERT(!Connection->State.ShutdownComplete);
    CXPLAT_DBG_ASSERT(TimerWheel->SlotCount != 0);
    uint32_t SlotIndex = TIME_TO_SLOT_INDEX(TimerWheel, ExpirationTime);






    CXPLAT_LIST_ENTRY* ListHead = &TimerWheel->Slots[SlotIndex];
    CXPLAT_LIST_ENTRY* Entry = ListHead->Blink;

    while (Entry != ListHead) {
        QUIC_CONNECTION* ConnectionEntry =
            CXPLAT_CONTAINING_RECORD(Entry, QUIC_CONNECTION, TimerLink);
        uint64_t EntryExpirationTime = ConnectionEntry->EarliestExpirationTime;

        if (ExpirationTime > EntryExpirationTime) {
            break;
        }

        Entry = Entry->Blink;
    }




    CxPlatListInsertHead(Entry, &Connection->TimerLink);

    QuicTraceLogVerbose(
        TimerWheelUpdateConnection,
        "[time][%p] Updating Connection %p.",
        TimerWheel,
        Connection);




    if (ExpirationTime < TimerWheel->NextExpirationTime) {
        TimerWheel->NextExpirationTime = ExpirationTime;
        TimerWheel->NextConnection = Connection;
        QuicTraceLogVerbose(
            TimerWheelNextExpiration,
            "[time][%p] Next Expiration = {%llu, %p}.",
            TimerWheel,
            ExpirationTime,
            Connection);
    } else if (Connection == TimerWheel->NextConnection) {
        QuicTimerWheelUpdate(TimerWheel);
    }





    if (TimerWheel->ConnectionCount >
        TimerWheel->SlotCount * QUIC_TIMER_WHEEL_MAX_LOAD_FACTOR) {
        QuicTimerWheelResize(TimerWheel);
    }
}

_IRQL_requires_max_(PASSIVE_LEVEL)
void
QuicTimerWheelGetExpired(
    _Inout_ QUIC_TIMER_WHEEL* TimerWheel,
    _In_ uint64_t TimeNow,
    _Inout_ CXPLAT_LIST_ENTRY* OutputListHead
    )
{




    BOOLEAN NeedsUpdate = FALSE;
    for (uint32_t i = 0; i < TimerWheel->SlotCount; ++i) {
        CXPLAT_LIST_ENTRY* ListHead = &TimerWheel->Slots[i];
        CXPLAT_LIST_ENTRY* Entry = ListHead->Flink;
        while (Entry != ListHead) {
            QUIC_CONNECTION* ConnectionEntry =
                CXPLAT_CONTAINING_RECORD(Entry, QUIC_CONNECTION, TimerLink);
            uint64_t EntryExpirationTime = ConnectionEntry->EarliestExpirationTime;
            if (EntryExpirationTime > TimeNow) {
                break;
            }
            Entry = Entry->Flink;
            CxPlatListEntryRemove(&ConnectionEntry->TimerLink);
            CxPlatListInsertTail(OutputListHead, &ConnectionEntry->TimerLink);
            if (ConnectionEntry == TimerWheel->NextConnection) {
                NeedsUpdate = TRUE;
            }
            QuicConnAddRef(ConnectionEntry, QUIC_CONN_REF_WORKER);
            QuicConnRelease(ConnectionEntry, QUIC_CONN_REF_TIMER_WHEEL);
            TimerWheel->ConnectionCount--;
        }
    }
    if (NeedsUpdate) {
        QuicTimerWheelUpdate(TimerWheel);
    }
}
