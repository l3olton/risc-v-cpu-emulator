#ifndef __REG_FILE
#define __REG_FILE

#include <stdint.h>
#include <stdio.h>

#define XLEN_64

#ifdef XLEN_32
typedef int32_t XLen;
typedef uint32_t UXLen;
#endif

#ifdef XLEN_64
typedef int64_t XLen;
typedef uint64_t UXLen;
#endif

typedef uint8_t RegSelect;

XLen reg_file[32];

RegSelect reg_file_read_select_1;
RegSelect reg_file_read_select_2;
XLen reg_file_read_data_1;
XLen reg_file_read_data_2;

RegSelect reg_file_write_select;
XLen reg_file_write_data;

void register_file_clock(void)
{
  reg_file[reg_file_write_select] = reg_file_write_data;
}

void register_file_enable(void)
{
  reg_file_read_data_1 = reg_file[reg_file_read_select_1];
  reg_file_read_data_2 = reg_file[reg_file_read_select_2];
}

#endif
