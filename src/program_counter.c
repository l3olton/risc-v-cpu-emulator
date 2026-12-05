#include "register_file.c" // TODO: move types

UXLen pc;

void pc_reset(void)
{
  pc = 0x0;
}

void pc_increment(void)
{
  pc += 0x4;
}
