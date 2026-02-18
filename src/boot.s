.set MB2_MAGIC, 0xE85250D6
.set MB2_ARCH, 0
.set MB2_HEADER_LEN, multiboot_header_end - multiboot_header
.set MB2_CHECKSUM, -(MB2_MAGIC + MB2_ARCH + MB2_HEADER_LEN)

.section .multiboot_header,"a"
.align 8
multiboot_header:
    .long MB2_MAGIC
    .long MB2_ARCH
    .long MB2_HEADER_LEN
    .long MB2_CHECKSUM

    # required end tag
    .short 0
    .short 0
    .long 8
multiboot_header_end:

.section .text
.global _start
.type _start, @function
_start:
    mov esp, offset stack_top
    call kernel_main

1:
    cli
    hlt
    jmp 1b

.size _start, . - _start

.section .bss
.align 16
stack_bottom:
    .skip 16384
stack_top:

.section .note.GNU-stack,"",@progbits
