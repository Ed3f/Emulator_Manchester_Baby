// Importa i moduli standard necessari:
// - env: per leggere gli argomenti passati da riga di comando
// - fs: per leggere il file di input
// - process: per terminare il programma in caso di errore

use std::env;
use std::fs;
use std::process;

mod cpu;
mod interpreter;    

use cpu::{CPU, run};
use interpreter::{load_asm_to_memory, load_snap_to_memory, print_memory, save_snapshot};

fn print_help(program: &str){
    println!("Usage:");
    println!("  {} <path_to_asm_file>", program);
    println!("      Build the initial memory snapshot from a mnemonic .asm file,",);
    println!("      print it, execute the program, then print/save the final memory.");
    println!();
    println!("  {} <path_to_snap_file> -s", program);
    println!("      Load an existing memory snapshot from a .snap file,",);
    println!("      execute the program, then print/save the final memory.");
    println!();
    println!("  {} -h", program);
    println!("      Show this help message.");
}



fn main() {
let args: Vec<String> = env::args().collect();

    match args.as_slice() {
        [program, flag] if flag == "-h" => {
            println!("Usage:");
            println!("  {} <file.asm>", program);
            println!("  {} <file.snap> -s", program);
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

            let mut cpu = CPU::new(1);
            run(&mut cpu, &mut memory);

            println!("--- SNAPSHOT FINALE ---");
            print_memory(&memory);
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

            let mut cpu = CPU::new(1);
            run(&mut cpu, &mut memory);

            println!("--- SNAPSHOT FINALE ---");
            print_memory(&memory);
            save_snapshot("memory_final.txt", &memory);
        }

        [program, ..] => {
            eprintln!("Type {} -h for all available options.", program);
            process::exit(1);
        }

        [] => {
            process::exit(1);
        }
    }

}
