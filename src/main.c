#include <stdio.h>
#include <stdint.h>
#include "register_file.c"

// fetch - decode - execute

XLen data_bus;
UXLen address_bus;


UXLen pc;
// in (address bus), out (address bus)
// clock (in), enable (on address bus), reset

void pc_clock(void)
{
  pc = address_bus;
}

void pc_enable(void)
{
  address_bus = pc;
}

void pc_reset(void)
{
  pc = 0x0;
}


// ALU
// a, b, out (data bus)
// clock, enable (on data bus)

XLen val1, val2, result;

void alu_clock(void)
{
  val1 = rs1;
  val2 = rs2; // or imm
  // depending on funct3 and funct7
  // val2 can be from reg or imm
  // val1 from reg
}

void alu_enable(void)
{
  data_bus = val1 + val2; // start only with add
}




// address in memory, size of value to retrieve in bytes
UXLen fetch_instruction(const UXLen address, const uint8_t size)
{
  uint_32t instruction = 0;

  for (uint8_t i = 0; i < size; ++i) {
    instruction |= mem[address + i] << (8 * (size - i - 1));
  }

  return instruction;
}

XLen add(XLen a, XLen b)
{
  return a + b;
}

int main(void)
{
  x[0] = 0;

  // load some instructions

  // addi rd, rs1, imm

  mem[0x0] = 0b00000000; // addi x6, x0, 3
  mem[0x1] = 0b00110000; // 30
  mem[0x2] = 0b00000011; // 3
  mem[0x3] = 0b00010011; // 13
  
  mem[0x4] = 0b00000000; // addi x7, x6, 2
  mem[0x5] = 0b00100011;
  mem[0x6] = 0b00000011;
  mem[0x7] = 0b10010011;

  pc = 0x00000000;

  // fetch
  uint_32_t instruction = fetch_instruction(pc, 4);

  // decode
  uint8_t opcode = instruction & 0x7f;
  uint8_t rd = (instruction >> 7) & 0x1f;
  uint8_t funct3 = (instruction >> 12) & 0x07;
  uint8_t rs1 = (instruction >> 15) & 0x1f;

  // TODO: immediate value

  if (opcode == 0b00010011) { // I-type instruction
    XLen imm = (instruction >> 20) & 0xfff; // TODO: sign extension for negatives

    if (funct3 == 0x0) { // addi
      printf("addi x%d, x%d, %d\n", rd, rs1, imm);

      x[rd] = add(x[rs1], imm);
    }
  }

  for (int i = 0; i < 32; ++i) {
    printf("x%d: %d\n", i, x[i]);
  }
  
  return 0;
}
