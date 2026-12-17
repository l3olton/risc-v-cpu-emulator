// ==== PC ====

enum PCNext {
    Increment,
    Offset(i32),
    RegOffset(u32, i32),
}

struct PC {
    address: u32, // starting with RV32I
    next: PCNext,
}

impl PC {
    fn next(&mut self) {
        match self.next {
            PCNext::Offset(offset) => self.address = (self.address as i32 + offset) as u32,
            PCNext::RegOffset(reg_val, offset) => self.address = (reg_val as i32 + offset) as u32,
            PCNext::Increment => self.address += 4,
        };
        self.next = PCNext::Increment;
    }
}

// ==== Clock ====

struct Clock(bool); // TODO: maybe allow setting freq

// ==== Memory ====

const I_MEM_LEN: usize = 0x1000; // TODO: maybe make configurable

struct InstructionMem([u8; I_MEM_LEN]);

impl InstructionMem {
    fn fetch_instruction(&self, address: u32) -> u32 {
        let addr = address as usize;

        // only supporting little endian
        u32::from(self.0[addr])
            | u32::from(self.0[addr + 1]) << 8
            | u32::from(self.0[addr + 2]) << 16
            | u32::from(self.0[addr + 3]) << 24
    }
}

const D_MEM_LEN: usize = 0x1000; // TODO: maybe make configurable

struct DataMem([u8; D_MEM_LEN]);

// ==== Instruction Decoder ====

enum Instruction {
    I {
        opcode: u8,
        rd: u8,
        funct3: u8,
        rs1: u8,
        imm: i32,
    },
    R {
        opcode: u8,
        rd: u8,
        funct3: u8,
        rs1: u8,
        rs2: u8,
        funct7: u8,
    },
    S {
        opcode: u8,
        funct3: u8,
        rs1: u8,
        rs2: u8,
        imm: i32,
    },
    U {
        opcode: u8,
        rd: u8,
        imm: i32,
    },
    B {
        opcode: u8,
        funct3: u8,
        rs1: u8,
        rs2: u8,
        imm: i32,
    },
    J {
        opcode: u8,
        rd: u8,
        imm: i32,
    },
}

fn decode_instruction(i: u32) -> Option<Instruction> {
    let opcode = i as u8 & 0x7F;
    let rd = (i >> 7) as u8 & 0x1F;
    let funct3 = (i >> 12) as u8 & 0x7;
    let rs1 = (i >> 15) as u8 & 0x1F;
    let rs2 = (i >> 20) as u8 & 0x1F;
    let funct7 = (i >> 25) as u8 & 0x7F;

    match opcode {
        0x04 | 0x07 | 0x13 | 0x1B | 0x67 => Some(Instruction::I {
            opcode,
            rd,
            funct3,
            rs1,
            imm: (i & 0xFFFF0000) as i32 >> 20,
        }),
        0x2F | 0x33 | 0x3B | 0x53 => Some(Instruction::R {
            opcode,
            rd,
            funct3,
            rs1,
            rs2,
            funct7,
        }),
        0x23 | 0x27 => Some(Instruction::S {
            opcode,
            funct3,
            rs1,
            rs2,
            // TODO: redo imm
            imm: ((i as i32 >> 7) & 0x1F) | ((i as i32 >> 20) & 0xFE0),
        }),
        0x17 | 0x37 => Some(Instruction::U {
            opcode,
            rd,
            // TODO: redo
            imm: (i as i32 >> 12) & 0xFFFFF,
        }),
        0x63 => Some(Instruction::B {
            opcode,
            funct3,
            rs1,
            rs2,
            // TODO: redo
            imm: ((i as i32 >> 7) & 0x1E)
                | ((i as i32 >> 20) & 0x7E0)
                | (((i as i32) << 5) & 0x1000)
                | ((i as i32 >> 18) & 0x2000),
        }),
        0x6F => Some(Instruction::J {
            opcode,
            rd,
            imm: (((i >> 20) & 0x7FE) as i32)
                | (((i >> 9) & 0x400) as i32)
                | ((i & 0x7F800) as i32)
                | (((i as i32) >> 11) & 0x80000),
        }),
        _ => None,
    }
}

// ==== Register File ====

const REG_COUNT: usize = 32;
struct RegFile([u32; REG_COUNT]);

impl RegFile {
    // fn read(&self, reg1: u8, reg2: u8) -> (i32, i32) {
    // 	(self.0[reg1 as usize], self.0[reg2 as usize])
    // }

    fn read(&self, reg1: u8, reg2: Option<u8>) -> (u32, Option<u32>) {
        match reg2 {
            None => (self.0[reg1 as usize], None),
            Some(reg) => (self.0[reg1 as usize], Some(self.0[reg as usize])),
        }
    }

    // TODO: how to do only on clock signal
    fn write(&mut self, reg: u8, data: u32) {
        // reg x0 is hardwired to 0 and writing to it is a no-op
        if reg == 0 {
            return;
        };
        self.0[reg as usize] = data;
    }
}

// ==== ALU ====

enum AluOp {
    Add,
    Sub,
    And,
    Or,
    Xor,
    Not,
    GreaterThan,
    LessThan,
    Equal,
}

// TODO: clock
fn alu(operation: AluOp, a: u32, b: u32) -> u32 {
    match operation {
        AluOp::Add => a.wrapping_add(b),
        AluOp::Sub => a.wrapping_sub(b),
        AluOp::And => a & b,
        AluOp::Or => a | b,
        AluOp::Xor => a ^ b,
        // TODO
        _ => 0,
    }
}

// ==== Flash Instructions ====

fn flash_instructions(instructions: &[u32], mut imem: &mut InstructionMem) {
    let mut addr = 0;
    for i in instructions {
        imem.0[addr] = (i & 0xFF) as u8;
        imem.0[addr + 1] = ((i >> 8) & 0xFF) as u8;
        imem.0[addr + 2] = ((i >> 16) & 0xFF) as u8;
        imem.0[addr + 3] = ((i >> 24) & 0xFF) as u8;
        addr += 4;
    }
}

// ==== Main ====

fn main() {
    let Clock(mut clock) = Clock(false);

    let mut pc = PC {
        address: 0,
        next: PCNext::Increment,
    };

    let mut reg_file = RegFile([0; REG_COUNT]);

    let mut instr_mem = InstructionMem([0; I_MEM_LEN]);
    let mut data_mem = DataMem([0; D_MEM_LEN]);

    let test_instructions: [u32; _] = [
        0b000000001010_00000_000_01001_0010011, // 0x0000: addi x9,  x0, 10
        0b000000000110_00000_000_01010_0010011, // 0x0004: addi x10, x0, 6
        0b0000000_01010_01001_000_01011_0110011, // 0x0008: add  x11, x9, x10
        0b111111111110_00000_000_01001_0010011, // 0x000C: addi x9,  x0, -2
        0b0000000_01011_01001_000_01010_0110011, // 0x0010: add  x10, x9, x11
        0b000000000110_00000_000_01001_0010011, // 0x0014: addi x9,  x0, 6
        0b0100000_01001_01010_000_01011_0110011, // 0x0018: sub x11, x10, x9
        0b0_0000010010_0_00000000_00001_1101111, // 0x001C: jal x1, 0x24
        0b000000000001_00000_000_11111_0010011, // 0x0020: addi x31, x0, 1
        0b000000000001_00000_000_11110_0010011, // 0x0024: addi x30, x0, 1
        0b000000000001_00000_000_11101_0010011, // 0x0028: addi x29, x0, 1
        0b000000000001_00000_000_11100_0010011, // 0x002C: addi x28, x0, 1
        0b000000000001_00000_000_11011_0010011, // 0x0030: addi x27, x0, 1
        0b000000000001_00000_000_11010_0010011, // 0x0034: addi x26, x0, 1
        0b000000000001_00000_000_11001_0010011, // 0x0038: addi x25, x0, 1
        0b0_0000010010_0_00000000_00000_1101111, // 0x003C: jal x0, 0x24
        0b000000000101_00000_000_01001_0010011, // 0x0040: addi x9,  x0, 5
        0b000000000111_00000_000_01010_0010011, // 0x0044: addi x10, x0, 7
        0b000000000011_01010_000_01010_0010011, // 0x0048: addi x10, x10, 3
        0b0000000_01010_01001_000_01011_0110011, // 0x004C: add  x11, x9, x10
        0b000000000000_00001_000_00000_1100111, // 0x0050: jalr x0, 0(x1)
        0b000000000000_00000_000_00000_0000011, // 0x0054: nop = addi, x0, x0 ,0
        0b000000000000_00000_000_00000_0000011, // 0x0058: nop = addi x0, x0, 0
        0b000000000000_00000_000_00000_0000011, // 0x005C: nop = addi x0, x0, 0
        0b000000000001_00000_000_00110_0010011, // 0x0060: addi x6, x0, 1
    ];
    flash_instructions(&test_instructions, &mut instr_mem);

    while pc.address < I_MEM_LEN.try_into().unwrap() {
        // rising clock edge
        if clock {
            let raw_instruction = instr_mem.fetch_instruction(pc.address);
            let instruction = decode_instruction(raw_instruction);

            match instruction {
                None => {
                    // todo: after implementing all instructions, an invalid instruction should not be ignored
                } //println!("Invalid instruction"),
                Some(i) => {
                    match i {
                        Instruction::I {
                            opcode,
                            rd,
                            funct3,
                            rs1,
                            imm,
                        } => {
                            match (opcode, funct3) {
                                // addi
                                (0x13, 0x0) => {
                                    let (reg1, _) = reg_file.read(rs1, None);
                                    let alu_result = alu(AluOp::Add, reg1, imm as u32);
                                    reg_file.write(rd, alu_result);
                                }
                                // jalr. TODO: does funct3 000 relate to using alu add
                                (0x67, 0x0) => {
                                    let (reg, _) = reg_file.read(rs1, None);
                                    reg_file.write(rd, pc.address + 4);
                                    pc.next = PCNext::RegOffset(reg, imm);
                                }
                                // TODO: decide what to do here
                                _ => (),
                            }
                        }
                        Instruction::R {
                            opcode,
                            rd,
                            funct3,
                            rs1,
                            rs2,
                            funct7,
                        } => {
                            match (opcode, funct3, funct7) {
                                // add
                                (0x33, 0x0, 0x0) => {
                                    let (reg1, reg2) = reg_file.read(rs1, Some(rs2));
                                    let alu_result = alu(
                                    AluOp::Add,
                                    reg1,
                                    reg2.expect("Instruction: {instruction}. Issue reading register x{rs2}"),
                                );
                                    reg_file.write(rd, alu_result);
                                }
                                // sub
                                (0x33, 0x0, 0x20) => {
                                    // TODO: maybe group common opcodes
                                    let (reg1, reg2) = reg_file.read(rs1, Some(rs2));
                                    let alu_result = alu(
                                    AluOp::Sub,
                                    reg1,
                                    reg2.expect("Instruction: {instruction}. Issue reading register x{rs2}"),
                                );
                                    reg_file.write(rd, alu_result);
                                }
                                // TODO: decide what to do here
                                _ => (),
                            }
                        }
                        Instruction::S { opcode, .. } => {
                            println!("Instruction type S: {:#04x}", opcode)
                        }
                        Instruction::J { opcode, rd, imm } => {
                            match (opcode, rd, imm) {
                                // jal
                                (0x6F, _, _) => {
                                    let link_addr = pc.address + 4;
                                    reg_file.write(rd, link_addr);
                                    pc.next = PCNext::Offset(imm);
                                }
                                _ => println!("Instruction type J, variation not implemented"),
                            }
                        }
                        Instruction::U { opcode, .. } => {
                            println!("Instruction type U: {:#04x}", opcode)
                        }
                        Instruction::B { opcode, .. } => {
                            println!("Instruction type B: {:#04x}", opcode)
                        }
                    }
                }
            }

            pc.next();
        }

        clock = !clock;
    }

    for (index, reg) in reg_file.0.iter().enumerate() {
        println!("x{index:02}: {reg}");
    }
    println!(" pc: {:#04x}", pc.address);
}
