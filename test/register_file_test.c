#include <assert.h>
#include <stdio.h>
#include "../src/register_file.c"

int register_file_test(void)
{
  reg_file_write_data = 27;
  reg_file_write_select = 0x6;

  register_file_clock();

  // TOOD: count passed/failed and dont exit on first failure
  assert((reg_file[reg_file_write_select] == 27) && "Register write failed");
  printf("Register write succeeded\n");

  reg_file_read_select_1 = 0x6;
  register_file_enable();

  assert((reg_file_read_data_1 == 27) && "Register read failed");
  printf("Register read succeeded\n");

  return 0;
}
