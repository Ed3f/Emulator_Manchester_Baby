use std::process;
use crate::interpreter::MEMORY_SIZE;

// Enum che rappresenta tutti gli opcode supportati.
#[derive(Debug, Clone, Copy)]

pub struct CPU {
    // Registri interni del Manchester Baby
    acc: i32, // Accumulatore
    pc: usize, // Program Counter
    halted: bool, // Flag per indicare se la CPU è ferma
}
impl CPU {
    pub fn new(pc: usize) -> Self {
        Self {
            acc: 0,
            pc,
            halted: false,
        }
    }
    pub fn is_halted(&self) -> bool {
        self.halted
    }
    pub fn acc_value(&self) -> i32 {
        self.acc
    }
    pub fn pc_value(&self) -> usize {
        self.pc
    }

}
//Decodifica una word di istruzione per estrarre l'operando e l'opcode.
pub fn decode_operand(word: u32) -> u32 { 
    word & 0b1_1111
}

// Decodifica una word di istruzione per estrarre l'opcode.
pub fn decode_opcode(word: u32) -> u32 {
    (word >> 13) & 0b111
}


pub fn step(cpu: &mut CPU, memory: &mut [u32; MEMORY_SIZE]) {
    cpu.pc = (cpu.pc + 1) % MEMORY_SIZE;
    let instruction = memory[cpu.pc];

    let opcode = decode_opcode(instruction);
    let operand = decode_operand(instruction) as usize;

    match opcode {
        0b000 => cpu.pc = memory[operand] as i32 as usize,                 // JMP
        0b100 => cpu.pc = (cpu.pc as i32).wrapping_add(memory[operand] as i32) as usize, // JRP
        0b010 => cpu.acc = (0i32).wrapping_sub(memory[operand] as i32),   // LDN
        0b110 => memory[operand] = cpu.acc as u32,                        // STO
        0b001 => cpu.acc = cpu.acc.wrapping_sub(memory[operand] as i32),  // SUB
        0b011 => {
            if cpu.acc < 0 {
                cpu.pc = (cpu.pc + 1) % MEMORY_SIZE;
            }
        }
        0b111 => cpu.halted = true,                                       // STP
        _ => { /* errore */ }
    }
}

pub fn run(cpu: &mut CPU, memory: &mut [u32; MEMORY_SIZE]) {
    while !cpu.halted {
        step(cpu, memory);
    }
}