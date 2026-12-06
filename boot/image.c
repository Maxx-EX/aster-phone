/* Aster Boot — 内嵌内核镜像的定位与加载 */
#include "image.h"
#include "board.h"

extern uint8_t __payload_start[];
extern uint8_t __payload_end[];

const void *image_payload(void) { return (const void *)__payload_start; }
size_t      image_size(void)    { return (size_t)(__payload_end - __payload_start); }

/* 裸内存拷贝：此时还没有 libc，也不能用 memcpy（可能被编译器内联成 SIMD） */
int image_load_to(uint64_t dst, const void *src, size_t len)
{
    if (len > ASTER_KERNEL_MAX) return -1;
    volatile uint8_t *d = (volatile uint8_t *)dst;
    const uint8_t *s = (const uint8_t *)src;
    /* 段重叠时必须从尾部往前拷（= memmove）。
     * 内嵌 payload 段在 0x40085000，目标 0x40200000；镜像一旦超过 1.5 MiB，
     * 源区间就压到目标区间上，正序拷贝会先把自己的尾巴写坏 —— 4 KiB 一段的
     * 逐字节拷贝在那时看起来"正常返回"，但跳进去几行就崩。 */
    if ((uintptr_t)d > (uintptr_t)s && (uintptr_t)d < (uintptr_t)s + len) {
        for (size_t i = len; i > 0; i--) d[i - 1] = s[i - 1];
    } else {
        for (size_t i = 0; i < len; i++) d[i] = s[i];
    }

    /* 让内核能读到刚写入的代码：清数据缓存 + 无效指令缓存 */
    __asm__ volatile("dsb sy" ::: "memory");
    __asm__ volatile("dc cvau, %0" :: "r"(dst));
    __asm__ volatile("dsb sy" ::: "memory");
    __asm__ volatile("ic ialluis" ::: "memory");
    __asm__ volatile("dsb sy; isb" ::: "memory");
    return 0;
}

void image_jump(uint64_t entry, void *arg)
{
    register uint64_t x0 __asm__("x0") = (uint64_t)arg;
    register uint64_t x1 __asm__("x1") = entry;
    __asm__ volatile(
        "dsb sy\n"
        "isb\n"
        "br  x1\n"
        : : "r"(x0), "r"(x1) : "memory");
}
