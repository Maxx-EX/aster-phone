/* Aster Boot — 链接脚本
 * QEMU virt 的 RAM 起始于 0x40000000，QEMU 的 -kernel 会把 ELF 载入到这里。
 * 我们把自己放在 0x40080000，避开 QEMU 放在 0x40000000 的少量保留区。
 */
ENTRY(_start)

/* 加载基址：QEMU virt 为 0x40080000；树莓派构建时由 Makefile 用 sed 替换 */
SECTIONS
{
    /* 引导栈放在镜像下面，别放 .bss 后面。
       内核镜像要拷到 0x40200000，镜像一大（>1.8 MiB）就会盖到
       "紧跟在 .bss 后面" 的那块栈，拷贝循环直接把自己跑崩。
       0x40070000 在 QEMU virt 的 RAM 里，也在 .text 之下，永不重叠。 */
    /* bootinfo 也躲开 0x40200000 那片内核落地区 */
    . = 0x40060000;
    .bootinfo : { KEEP(*(.bootinfo)) }

    . = 0x40070000;
    __stack_bottom = .;
    . = . + 0x10000;          /* 64 KiB 引导栈 */
    __stack_top = .;

    . = 0x40080000;

    .text : {
        KEEP(*(.text.boot))
        *(.text .text.*)
    }

    .rodata : {
        *(.rodata .rodata.*)
    }

    /* 内核镜像以二进制块的形式内嵌在引导器里。
       校验系统在运行时对这个区间做 HMAC-SHA256。 */
    . = ALIGN(4096);
    .payload : {
        __payload_start = .;
        KEEP(*(.payload))
        __payload_end = .;
    }

    /* 段间 4 KiB 对齐：为 MMU 按页给权限（只读/可写分离）铺路 */
    . = ALIGN(4096);
    .data : {
        *(.data .data.*)
        /* C 代码里的 GOT/PLT 引用兜底：位置相关的 .got 也要落进这里 */
        *(.got .got.plt)
        *(.igot .igot.plt)
        *(.data.rel.ro .data.rel.ro.*)
    }

    . = ALIGN(4096);
    __bss_start = .;
    .bss : {
        *(.bss .bss.*)
        *(COMMON)
    }
    . = ALIGN(16);
    __bss_end = .;

    /DISCARD/ : {
        *(.comment)
        *(.note*)
        *(.eh_frame*)
    }
}
