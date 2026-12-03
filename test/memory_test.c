#include <assert.h>
#include <stdio.h>
#include "../src/memory.c"

int memory_test(void)
{
  mem_address = 0x100;
  mem_write_data = 0x41;

  for (; mem_address < 0x103; ++mem_address) {
    memory_write();
    mem_write_data++;
  }

  mem_address = 0x100;
  int expected = 65;

  for (; mem_address < 0x103; ++mem_address) {
    memory_read();
    assert((mem_read_data == expected++) && "Memory write and/or read failed");
  }

  printf("Memory write and read succeeded\n");

  return 0;
}
