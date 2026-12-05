#include <stdio.h>
#include <assert.h>
#include "../src/program_counter.c"

int program_counter_test(void)
{
  pc_reset();

  assert((pc == 0) && "PC reset failed");
  printf("PC reset succeeded\n");

  pc_increment();
  pc_increment();
  pc_increment();

  assert((pc == 0xC) && "PC increment failed");
  printf("PC increment succeeded\n");

  return 0;
}
