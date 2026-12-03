#include <stdint.h>
#include "register_file.c" // included for xlen TODO: move types

uint8_t mem[4096]; // TODO: maybe make configurable

UXLen mem_address;
UXLen mem_write_data;
UXLen mem_read_data;

// can be done anytime
void memory_read(void)
{
  mem_read_data = mem[mem_address];
}

// only on rising clock edge
void memory_write(void)
{
  mem[mem_address] = mem_write_data;
}
