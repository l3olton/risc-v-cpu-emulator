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
            imm: ((i >> 7) & 0x1F) as i32 | ((i >> 20) & 0xFE0) as i32,
        }),
        0x17 | 0x37 => Some(Instruction::U {
            opcode,
            rd,
            // TODO: redo
            imm: (i >> 12) as i32 & 0xFFFFF,
        }),
        0x63 => Some(Instruction::B {
            opcode,
            funct3,
            rs1,
            rs2,
            // TODO: redo
            imm: ((i >> 7) & 0x1E) as i32
                | ((i >> 20) & 0x7E0) as i32
                | ((i << 5) & 0x1000) as i32
                | ((i >> 18) & 0x2000) as i32,
        }),
        0x6F => Some(Instruction::J {
            opcode,
            rd,
            imm: ((i >> 20) & 0x7FE) as i32
                | ((i >> 9) & 0x800) as i32
                | (i & 0xFF) as i32
                | ((i >> 11) & 0x100000) as i32,
        }),
        _ => None,
    }
}

// ==== Register File ====

const REG_COUNT: usize = 32;
struct RegFile([i32; REG_COUNT]);

impl RegFile {
    // fn read(&self, reg1: u8, reg2: u8) -> (i32, i32) {
    // 	(self.0[reg1 as usize], self.0[reg2 as usize])
    // }

    fn read(&self, reg1: u8, reg2: Option<u8>) -> (i32, Option<i32>) {
        match reg2 {
            None => (self.0[reg1 as usize], None),
            Some(reg) => (self.0[reg1 as usize], Some(self.0[reg as usize])),
        }
    }

    // TODO: how to do only on clock signal
    fn write(&mut self, reg: u8, data: i32) {
        // reg x0 is hardwired to 0 and writing to it is a no-op
        if reg == 0x0 {
            return;
        };
        self.0[reg as usize] = data;
    }
}

// ==== ALU ====

enum AluOp {
    Add, // TODO: check overflow behaviour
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
fn alu(operation: AluOp, a: i32, b: i32) -> i32 {
    match operation {
        AluOp::Add => a + b,
        AluOp::Sub => a - b,
        AluOp::And => a & b,
        AluOp::Or => a | b,
        AluOp::Xor => a ^ b,
        // TODO
        _ => 0,
    }
}

// ==== Main ====

fn main() {
    let Clock(mut clock) = Clock(false);

    let mut pc = PC { address: 0x0 };

    let mut reg_file = RegFile([0; REG_COUNT]);

    let mut instr_mem = InstructionMem([0; MEM_LEN]);
    let mut data_mem = DataMem([0; MEM_LEN]);

    let test_instructions: [u32; _] = [
        0x00A00493, // addi x9,  x0, 10
        0x00600513, // addi x10, x0, 6
        0x00A485B3, // add  x11, x9, x10
        0xFFE00493, // addi x9,  x0, -2
        0x00B48533, // add  x10, x9, x11
	0x00600493, // addi x9,  x0, 6
	0x409505B3, // sub x11, x10, x9
    ];

    let mut addr = 0x0;
    for i in test_instructions {
        instr_mem.0[addr] = (i & 0xFF) as u8;
        instr_mem.0[addr + 1] = ((i >> 8) & 0xFF) as u8;
        instr_mem.0[addr + 2] = ((i >> 16) & 0xFF) as u8;
        instr_mem.0[addr + 3] = ((i >> 24) & 0xFF) as u8;
        addr += 4;
    }

    while pc.address < 0x1000 {
        // rising clock edge
        if clock {
            let raw_instruction = instr_mem.fetch_instruction(pc.address);
            let instruction = decode_instruction(raw_instruction);

            // let decoded_instruction = if let

            match instruction {
                None => (), //println!("Invalid instruction"),
                Some(i) => match i {
                    Instruction::I {
                        opcode,
                        rd,
                        funct3,
                        rs1,
                        imm,
                    } => {
                        match (opcode, funct3) {
                            (0x13, 0x0) => {
                                let (reg1, _) = reg_file.read(rs1, None);

                                let alu_result = alu(AluOp::Add, reg1, imm);

                                reg_file.write(rd, alu_result);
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
                            (0x33, 0x0, 0x0) => {
                                let (reg1, reg2) = reg_file.read(rs1, Some(rs2));

                                let alu_result = alu(
                                    AluOp::Add,
                                    reg1,
                                    reg2.expect("Instruction: {instruction}. Issue reading register x{rs2}"),
                                );

                                reg_file.write(rd, alu_result);
                            },
			    (0x33, 0x0, 0x20) => { // TODO: maybe group common opcodes
				let (reg1, reg2) = reg_file.read(rs1, Some(rs2));

                                let alu_result = alu(
                                    AluOp::Sub,
                                    reg1,
                                    reg2.expect("Instruction: {instruction}. Issue reading register x{rs2}"),
                                );

                                reg_file.write(rd, alu_result);				
			    },
                            // TODO: decide what to do here
                            _ => (),
                        }
                    }
                    Instruction::S { opcode, .. } => {
                        println!("Instruction type S: {:#04x}", opcode)
                    }
                    Instruction::J { opcode, .. } => {
                        println!("Instruction type J: {:#04x}", opcode)
                    }
                    Instruction::U { opcode, .. } => {
                        println!("Instruction type U: {:#04x}", opcode)
                    }
                    Instruction::B { opcode, .. } => {
                        println!("Instruction type B: {:#04x}", opcode)
                    }
                },
            }

            pc.increment();
        }

        clock = !clock;
    }

    for (index, reg) in reg_file.0.iter().enumerate() {
        println!("x{index:02}: {reg}");
    }
    println!(" pc: {:#04x}", pc.address);
}
