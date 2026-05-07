
format elf64 executable 3
segment readable executable

entry _start

_start:
    call main

main:
    mov eax, 60
    mov edi, 15
    syscall
