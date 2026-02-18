.global irq0_stub
.type irq0_stub, @function
irq0_stub:
    pusha
    call timer_interrupt_handler
    popa
    iretd

.size irq0_stub, . - irq0_stub

.section .note.GNU-stack,"",@progbits
