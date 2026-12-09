// ==== PC ====

struct PC {
    address: u32, // starting with RV32I
}

impl PC {
    fn increment(&mut self) {
        self.address += 0x4;
    }
}

// ==== Clock ====

struct Clock(bool); // TODO: maybe allow setting freq

// ==== Memory ====

const MEM_LEN: usize = 4096; // TODO: maybe make configurable

struct InstructionMem([u8; MEM_LEN]);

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

struct DataMem([u8; MEM_LEN]);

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

    let signed = i as i32; // ensures sign extension of immediate values

    match opcode {
        0x04 | 0x07 | 0x13 | 0x1B | 0x67 => Some(Instruction::I {
            opcode,
            rd,
            funct3,
            rs1,
            imm: (signed >> 20) & 0xFFF,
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
            imm: ((signed >> 7) & 0x1F) | ((signed >> 20) & 0xFE0),
        }),
        0x17 | 0x37 => Some(Instruction::U {
            opcode,
            rd,
            imm: (signed >> 12) & 0xFFFFF,
        }),
        0x63 => Some(Instruction::B {
            opcode,
            funct3,
            rs1,
            rs2,
            imm: ((signed >> 7) & 0x1E)
                | ((signed >> 20) & 0x7E0)
                | ((signed << 5) & 0x1000)
                | ((signed >> 18) & 0x2000),
        }),
        0x6F => Some(Instruction::J {
            opcode,
            rd,
            imm: ((signed >> 20) & 0x7FE)
                | ((signed >> 9) & 0x800)
                | (signed & 0xFF)
                | ((signed >> 11) & 0x100000),
        }),
        _ => None,
    }
}

// ==== Main ====

fn main() {
    let Clock(mut clock) = Clock(false);

    let mut pc = PC { address: 0x0 };

    let mut instr_mem = InstructionMem([0; MEM_LEN]);
    let mut data_mem = DataMem([0; MEM_LEN]);

    instr_mem.0[0x0] = 0x67;
    instr_mem.0[0x1] = 0x45;
    instr_mem.0[0x2] = 0x23;
    instr_mem.0[0x3] = 0x01;

    instr_mem.0[0x4] = 0xEF;
    instr_mem.0[0x5] = 0xCD;
    instr_mem.0[0x6] = 0xAB;
    instr_mem.0[0x7] = 0x89;

    instr_mem.0[0x8] = 0x3B;
    instr_mem.0[0x9] = 0x00;
    instr_mem.0[0xA] = 0x00;
    instr_mem.0[0xB] = 0x00;

    while pc.address < 0x10 {
        // TODO: max memory address
        if clock {
            // rising clock edge
            let instruction = instr_mem.fetch_instruction(pc.address);
            let instr = decode_instruction(instruction);

            match instr {
                None => println!("Invalid instruction"),
                Some(i) => match i {
                    Instruction::I { opcode, .. } => {
                        println!("Instruction type I: {:#04x}", opcode)
                    }
                    Instruction::R { opcode, .. } => {
                        println!("Instruction type R: {:#04x}", opcode)
                    }
                    _ => println!("Not implemented"),
                },
            }

            pc.increment();
        }

        clock = !clock;
    }

    println!("{:#010x}", pc.address);
}
