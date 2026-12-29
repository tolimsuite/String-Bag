#ifndef RBTREE_H
#define RBTREE_H

#include <stddef.h>

#define RB_RED   0
#define RB_BLACK 1

struct rb_node {
    unsigned long  rb_parent_color;
    struct rb_node *rb_right;
    struct rb_node *rb_left;
};

struct rb_root {
    struct rb_node *rb_node;
};

#define RB_ROOT (struct rb_root){ NULL }

#define container_of(ptr, type, member) \
    ((type *)((char *)(ptr) - offsetof(type, member)))

#define rb_entry(ptr, type, member) container_of(ptr, type, member)

#define rb_parent(r)   ((struct rb_node *)((r)->rb_parent_color & ~3))
#define rb_color(r)    ((r)->rb_parent_color & 1)
#define rb_is_red(r)   (!rb_color(r))
#define rb_is_black(r) rb_color(r)

static inline void rb_init_node(struct rb_node *rb)
{
    rb->rb_parent_color = 0;
    rb->rb_right = NULL;
    rb->rb_left = NULL;
}

static inline int RB_EMPTY_NODE(const struct rb_node *node)
{
    return node->rb_parent_color == 0;
}

static inline int RB_EMPTY_ROOT(const struct rb_root *root)
{
    return root->rb_node == NULL;
}

struct rb_node *rb_first(const struct rb_root *root);
struct rb_node *rb_last(const struct rb_root *root);
struct rb_node *rb_next(const struct rb_node *node);
struct rb_node *rb_prev(const struct rb_node *node);

void rb_insert_color(struct rb_node *node, struct rb_root *root);
void rb_erase(struct rb_node *node, struct rb_root *root);
void rb_replace_node(struct rb_node *victim, struct rb_node *new,
                     struct rb_root *root);

static inline void rb_link_node(struct rb_node *node,
                                struct rb_node *parent,
                                struct rb_node **rb_link)
{
    node->rb_parent_color = (unsigned long)parent;
    node->rb_left = node->rb_right = NULL;
    *rb_link = node;
}

#define rb_for_each_entry(pos, root, member)                    \
    for (pos = rb_entry(rb_first(root), typeof(*pos), member);  \
         &pos->member != NULL;                                  \
         pos = rb_entry(rb_next(&pos->member), typeof(*pos), member))

#endif
