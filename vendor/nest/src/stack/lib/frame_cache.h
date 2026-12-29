#ifndef FRAME_CACHE_H
#define FRAME_CACHE_H

#include <stdatomic.h>
#include <stdint.h>
#include <xdp/xsk.h>

#include "base.h"

#define FRAME_PAGE_SIZE 4096U
#define FRAME_ALIGN16(value) (((uint32_t)(value) + 15U) & ~15U)
#define FRAME_TX_METADATA_LEN ((uint32_t)sizeof(struct xsk_tx_metadata))

#define FRAME_SLOT_CLASS_COUNT 6U
#define FRAME_SLOT_SIZE_1 128U
#define FRAME_SLOT_SIZE_2 254U
#define FRAME_SLOT_SIZE_3 512U
#define FRAME_SLOT_SIZE_4 1024U
#define FRAME_SLOT_SIZE_5 1800U
#define FRAME_SLOT_DEFAULT_DATA_LEN FRAME_SLOT_SIZE_6

#define THREAD_FRAME_CACHE_LIMIT 64U
#define THREAD_FRAME_CACHE_LOW 32U
#define GLOBAL_FRAME_CACHE_LIMIT 1024U

typedef struct page_info page_info;
typedef struct frame_slot frame_slot;

typedef struct frame_cache {
    frame_slot *entries[FRAME_SLOT_CLASS_COUNT][THREAD_FRAME_CACHE_LIMIT];
    uint16_t count[FRAME_SLOT_CLASS_COUNT];
} frame_cache;

struct page_info {
    ref_info ref;
};

struct frame_slot {
    ref_info ref;
    page_info *page;
    uint8_t *data;
    uint16_t slot_size;
};

static inline frame_slot *frame_slot_from_rx_frame(void *frame)
{
    return (frame_slot*)((uint8_t*)frame +
                         FRAME_ALIGN16(sizeof(page_info)));
}

#define FRAME_SLOT_FULL_HEADROOM \
    FRAME_ALIGN16(FRAME_ALIGN16(sizeof(page_info)) + sizeof(frame_slot) + \
                  FRAME_TX_METADATA_LEN)
#define FRAME_SLOT_SIZE_6 (FRAME_PAGE_SIZE - FRAME_SLOT_FULL_HEADROOM)
#define FRAME_SLOT_MAX_SIZE FRAME_SLOT_SIZE_6

typedef struct data_info {
    frame_slot *slot;
    uint8_t *buf_start;
    uint8_t *buf_end;
    uint8_t *start;
    uint8_t *end;
    struct data_info *next;
} data_info;

void frame_global_cache_init(void);
void frame_cache_init(frame_cache *cache);
void frame_cache_reset(frame_cache *cache);
void frame_global_cache_reset(void);

uint32_t frame_rx_headroom(void);
frame_slot *frame_slot_alloc(uint32_t min_data_len);

void free_data_info(data_info *info);
data_info *alloc_data_info(uint32_t size);
data_info *create_data_info(frame_slot *slot, uint32_t buf_start,
                            uint32_t buf_end, uint32_t start, uint32_t end);
void copy_data_info(data_info *dst, const data_info *src);

#endif
