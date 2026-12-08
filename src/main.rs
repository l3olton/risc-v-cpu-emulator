// ==== PC ====

struct PC {
    address: u32 // starting with RV32I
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
    I(u32),
    R(u32),
    S(u32),
    U(u32),
    B(u32),
    J(u32),
}

fn get_instruction_type(i: u32) -> Option<Instruction> {
    match i & 0x7F {
	0x04 | 0x07 | 0x13 | 0x1B | 0x67 => Some(Instruction::I(i)),
	0x2F | 0x33 | 0x3B | 0x53        => Some(Instruction::R(i)),
	0x23 | 0x27                      => Some(Instruction::S(i)),
	0x17 | 0x37                      => Some(Instruction::U(i)),
	0x63                             => Some(Instruction::B(i)),
	0x6F                             => Some(Instruction::J(i)),
	_ => None
    }
}

// impl Instruction {
//     fn decode(&self) {
// 	match self {
// 	    Instruction::I
// 	}
//     }
// }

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

    while pc.address < 0x10 { // TODO: max memory address
	if clock { // rising clock edge
	    let instruction = instr_mem.fetch_instruction(pc.address);
	    let instr = get_instruction_type(instruction);

	    match instr {
		None => println!("Invalid instruction"),
		Some(i) => match i {
		    Instruction::I(val) => println!("Instruction type I: {:#010x}", val),
		    Instruction::R(val) => println!("Instruction type R: {:#010x}", val),
		    _ => println!("Not implemented")
		}
	    }

	    pc.increment();
	}

	clock = !clock;	
    }

    println!("{:#010x}", pc.address);
}
