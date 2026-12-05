#include "register_file_test.c"
#include "memory_test.c"
#include "program_counter_test.c"

int main(void)
{
  register_file_test();
  memory_test();
  program_counter_test();

  return 0;
}
