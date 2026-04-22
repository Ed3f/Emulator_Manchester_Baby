use std::env;
use std::fs;
use std::process;
use std::thread::sleep;
use std::time::Duration;
use std::io::{self, Write};
mod cpu;
mod interpreter;

use cpu::{CPU, run, step};
use interpreter::{
    load_asm_to_memory,
    load_snap_to_memory,
    print_memory,
    save_snapshot,
    MEMORY_SIZE,
};

fn print_help(program: &str) {
    println!("Usage:");
    println!("  {} <file.asm>", program);
    println!("  {} <file.asm> -r", program);
    println!("  {} <file.snap> -s", program);
    println!("  {} <file.snap> -s -r", program);
    println!("  {} -h", program);
}


fn render_state(memory: &[u32; MEMORY_SIZE], cpu: &CPU) {

    print!("\x1B[2J\x1B[H");

    println!(
    "PC={} ACC={} M30={} M31={}",
    cpu.pc_value(),
    cpu.acc_value(),
    memory[30], memory[31]);
    println!();

    for (addr, word) in memory.iter().enumerate() {
        let pc_marker = if addr == cpu.pc_value() as usize { ">" } else { " " };

        print!("{} ", pc_marker);

        for addr in 28..32 {
        let word = memory[addr];
        for bit in 0..32 {
            let pixel = (word >> bit) & 1;
            print!("{}", if pixel == 1 { '*' } else { '-' });
        }
        println!();
    }

    io::stdout().flush().unwrap();

        println!();
    }

    io::stdout().flush().unwrap();
}


fn run_realtime(cpu: &mut CPU, memory: &mut [u32; MEMORY_SIZE], delay_ms: u64) {
    render_state(memory, cpu);
    sleep(Duration::from_millis(delay_ms));

    while !cpu.is_halted() {
        step(cpu, memory);
        render_state(memory, cpu);
        sleep(Duration::from_millis(delay_ms));
    }

    // niente clear finale: così resta visibile l'ultimo frame animato
    println!();
    println!("Esecuzione terminata.");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.as_slice() {
        [program, flag] if flag == "-h" => {
            print_help(program);
            process::exit(0);
        }

        [_, input_path] => {
            let content = fs::read_to_string(input_path).unwrap_or_else(|e| {
                eprintln!("Errore lettura file: {}", e);
                process::exit(1);
            });

            let mut memory = load_asm_to_memory(&content);

            println!("--- SNAPSHOT INIZIALE ---");
            print_memory(&memory);
            save_snapshot("memory_snapshot.txt", &memory);

            let mut cpu = CPU::new(0);
            run(&mut cpu, &mut memory);

            println!("--- SNAPSHOT FINALE ---");
            print_memory(&memory);
            save_snapshot("memory_final.txt", &memory);
        }

        [_, input_path, flag] if flag == "-r" => {
            let content = fs::read_to_string(input_path).unwrap_or_else(|e| {
                eprintln!("Errore lettura file: {}", e);
                process::exit(1);
            });

            let mut memory = load_asm_to_memory(&content);
            let mut cpu = CPU::new(0);

            run_realtime(&mut cpu, &mut memory, 100);

            save_snapshot("memory_final.txt", &memory);
        }

        [_, input_path, flag] if flag == "-s" => {
            let content = fs::read_to_string(input_path).unwrap_or_else(|e| {
                eprintln!("Errore lettura file: {}", e);
                process::exit(1);
            });

            let mut memory = load_snap_to_memory(&content);

            println!("--- SNAPSHOT CARICATO ---");
            print_memory(&memory);

            let mut cpu = CPU::new(0);
            run(&mut cpu, &mut memory);

            println!("--- SNAPSHOT FINALE ---");
            print_memory(&memory);
            save_snapshot("memory_final.txt", &memory);
        }

        [_, input_path, flag1, flag2] if flag1 == "-s" && flag2 == "-r" => {
            let content = fs::read_to_string(input_path).unwrap_or_else(|e| {
                eprintln!("Errore lettura file: {}", e);
                process::exit(1);
            });

            let mut memory = load_snap_to_memory(&content);
            let mut cpu = CPU::new(0);

            run_realtime(&mut cpu, &mut memory, 800);

            save_snapshot("memory_final.txt", &memory);
        }

        [program, ..] => {
            eprintln!("Argomenti non validi.");
            eprintln!("Type {} -h for all available options.", program);
            process::exit(1);
        }

        [] => {
            process::exit(1);
        }
    }
}