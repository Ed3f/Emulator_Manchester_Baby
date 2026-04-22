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
}
//Decodifica una word di istruzione per estrarre l'operando e l'opcode.
pub fn decode_operand(word: u32) -> u32 { 
    word & 0b1_1111
}

// Decodifica una word di istruzione per estrarre l'opcode.
pub fn decode_opcode(word: u32) -> u32 {
    (word >> 13) & 0b111
}


pub fn step (cpu : &mut CPU, memory: &mut [u32; MEMORY_SIZE]){
    let instruction = memory[cpu.pc];
    let opcode = decode_opcode(instruction);
    let operand = decode_operand(instruction);
    
    cpu.pc += 1; // Avanza il program counter

    match opcode {
    0b000 => { // JMP
        cpu.pc = memory[operand as usize] as usize;
    }
    0b100 => { // JRP
        cpu.pc = (cpu.pc as i32)
            .wrapping_add(memory[operand as usize] as i32) as usize;
    }
    0b010 => { // LDN
        cpu.acc = 0_i32.wrapping_sub(memory[operand as usize] as i32);
    }
    0b110 => { // STO
        memory[operand as usize] = cpu.acc as u32;
    }
    0b001 => { // SUB
        cpu.acc = cpu.acc.wrapping_sub(memory[operand as usize] as i32);
    }
    0b011 => { // CMP
        if cpu.acc < 0 {
            cpu.pc += 1;
        }
    }
    0b111 => { // STP
        cpu.halted = true;
    }
    _ => {
        eprintln!("Opcode sconosciuto: {}", opcode);
        process::exit(1);
    }
}


}

pub fn run(cpu: &mut CPU, memory: &mut [u32; MEMORY_SIZE]) {
    while !cpu.halted {
        step(cpu, memory);
    }
}