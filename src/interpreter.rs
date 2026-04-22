
use std::fs;
use std::process;

pub const MEMORY_SIZE: usize = 32; // La memoria del Manchester Baby ha 32 parole da 32 bit ciascuna

// Enum che rappresenta tutti gli opcode supportati.
#[derive(Debug, Clone, Copy)]
pub enum Opcode {
    Jmp,
    Jrp,
    Ldn,
    Sto,
    Sub,
    Cmp,
    Stp,
}

impl Opcode {
    // Restituisce il codice binario a 3 bit associato a ciascuna istruzione.
    // Questi bit andranno poi inseriti nei bit 13..15 della word.
    pub fn bits(self) -> u32 {
        match self {
            Opcode::Jmp => 0b000,
            Opcode::Jrp => 0b100,
            Opcode::Ldn => 0b010,
            Opcode::Sto => 0b110,
            Opcode::Sub => 0b001,
            Opcode::Cmp => 0b011,
            Opcode::Stp => 0b111,
        }
    }
}

// Converte una stringa come "LDN" o "SUB" nel corrispondente valore enum Opcode.
// Se la stringa non corrisponde a nessuna istruzione valida, restituisce None.
pub fn parse_opcode(s: &str) -> Option<Opcode> {
    match s.to_uppercase().as_str() {
        "JMP" => Some(Opcode::Jmp),
        "JRP" => Some(Opcode::Jrp),
        "LDN" => Some(Opcode::Ldn),
        "STO" => Some(Opcode::Sto),
        "SUB" => Some(Opcode::Sub),
        "CMP" => Some(Opcode::Cmp),
        "STP" => Some(Opcode::Stp),
        _ => None,
    }
}

// Costruisce una word di istruzione da 32 bit.
// - operand viene inserito nei bit 0..4
// - opcode viene inserito nei bit 13..15
// Tutti gli altri bit restano a 0.
pub fn encode_instruction(op: Opcode, operand: u32) -> u32 {
    // Parte da una word completamente nulla.
    let mut word = 0u32;

    // Inserisce l'operando nei 5 bit meno significativi.
    // "& 0b1_1111" serve a prendere solo i primi 5 bit.
    word |= operand & 0b1_1111; // bits 0..4

    // Inserisce i 3 bit dell'opcode nelle posizioni 13..15.
    // "<< 13" sposta a sinistra i bit dell'opcode.
    word |= op.bits() << 13; // bits 13..15

    // Restituisce la word codificata.
    word
}

// Codifica un numero intero signed i32 dentro una word u32.
// In pratica mantiene la rappresentazione binaria in complemento a 2.
pub fn encode_number(value: i32) -> u32 {
    value as u32
}

// Converte una word in una stringa di 32 caratteri '0'/'1'
// nel formato usato dallo snapshot.
// Nota: i bit vengono stampati dal bit 0 al bit 31,
// quindi nell'ordine "particolare" usato dal simulatore.
pub fn word_to_snapshot_bits(word: u32) -> String {
    let mut s = String::with_capacity(32);

    // Scorre tutti i 32 bit della word.
    for bit in 0..32 {
        // Estrae il bit corrente:
        // sposta la word a destra di "bit" posizioni e prende l'ultimo bit.
        let b = (word >> bit) & 1;

        // Aggiunge '1' o '0' alla stringa finale.
        s.push(if b == 1 { '1' } else { '0' });
    }

    s
}

// Analizza una singola riga del file di input.
// Se la riga contiene un'istruzione o un dato valido, restituisce:
// (indirizzo_di_memoria, word_codificata)
// Se invece la riga è vuota o solo commento, restituisce None.
pub fn parse_line(line: &str) -> Option<(usize, u32)> {
    // Elimina l'eventuale commento dopo ';'
    // e rimuove spazi all'inizio/fine.
    let no_comment = line.split(';').next()?.trim();

    // Se la riga è vuota dopo aver tolto il commento, la ignora.
    if no_comment.is_empty() {
        return None;
    }

    // Divide la riga nella parte "indirizzo" e nel resto del contenuto.
    // Esempio: "00: LDN 10" -> ("00", " LDN 10")
    let (addr_str, rest) = no_comment.split_once(':')?;

    // Converte l'indirizzo in numero.
    let addr: usize = addr_str.trim().parse().ok()?;

    // Controlla che l'indirizzo sia compreso nella memoria disponibile.
    if addr >= MEMORY_SIZE {
        eprintln!("Indirizzo fuori memoria: {}", addr);
        process::exit(1);
    }

    // Divide il resto della riga in "parole".
    // Esempio: "LDN 10" -> ["LDN", "10"]
    let parts: Vec<&str> = rest.split_whitespace().collect();

    // Se non c'è nulla dopo i ':', ignora la riga.
    if parts.is_empty() {
        return None;
    }

    // Primo token = mnemonico dell'istruzione o "NUM".
    let mnemonic = parts[0].to_uppercase();

    // Caso speciale: NUM <valore>
    // Qui non stiamo codificando un'istruzione ma un dato numerico.
    if mnemonic == "NUM" {
        // NUM deve avere un valore associato.
        if parts.len() < 2 {
            eprintln!("NUM richiede un valore: {}", line);
            process::exit(1);
        }

        // Prova a convertire il valore in i32.
        let value: i32 = parts[1].parse().unwrap_or_else(|_| {
            eprintln!("Valore NUM non valido: {}", parts[1]);
            process::exit(1);
        });

        // Restituisce l'indirizzo e la word che rappresenta il numero.
        return Some((addr, encode_number(value)));
    }

    // Se non è NUM, allora deve essere una vera istruzione.
    // Converte il mnemonico nel relativo opcode.
    let op = parse_opcode(&mnemonic).unwrap_or_else(|| {
        eprintln!("Istruzione sconosciuta: {}", mnemonic);
        process::exit(1);
    });

    // Determina l'operando.
    // Alcune istruzioni come CMP e STP non hanno operando,
    // quindi in quel caso usiamo 0.
    let operand = match parts.len() {
    1 => 0, // nessun operando
    2 => {
        let x: u32 = parts[1].parse().unwrap_or_else(|_| {
            eprintln!("Operando non valido: {}", parts[1]);
            process::exit(1);
        });

        if x >= 32 {
            eprintln!("Operando fuori range (0..31): {}", x);
            process::exit(1);
        }

        x
    }
    _ => {
        eprintln!("Troppi argomenti nella riga");
        process::exit(1);
    }
};

    // Restituisce la coppia:
    // - indirizzo dove salvare la word
    // - word binaria codificata
    Some((addr, encode_instruction(op, operand)))
}
pub fn load_asm_to_memory(content: &str) -> [u32; MEMORY_SIZE] {
    let mut memory = [0u32; MEMORY_SIZE];

    for line in content.lines() {
        if let Some((addr, word)) = parse_line(line) {
            let no_comment = line.split(';').next().unwrap_or("").trim();

            if no_comment.contains("NUM") {
                memory[addr] = word;
            } else {
                let shifted_addr = addr + 1;

                if shifted_addr >= MEMORY_SIZE {
                    eprintln!("Indirizzo fuori memoria dopo shift: {}", shifted_addr);
                    process::exit(1);
                }

                memory[shifted_addr] = word;
            }
        }
    }

    memory
}

pub fn print_memory(memory: &[u32; MEMORY_SIZE]) {
    for (addr, word) in memory.iter().enumerate() {
        println!("{}:{}", addr, word_to_snapshot_bits(*word));
    }
}

pub fn save_snapshot(path: &str, memory: &[u32; MEMORY_SIZE]) {
    let mut snapshot = String::new();

    for (addr, word) in memory.iter().enumerate() {
        snapshot.push_str(&format!("{}:{}\n", addr, word_to_snapshot_bits(*word)));
    }

    fs::write(path, snapshot).unwrap_or_else(|e| {
        eprintln!("Errore scrittura file: {}", e);
        process::exit(1);
    });
}

pub fn load_snap_to_memory(content: &str) -> [u32; MEMORY_SIZE] {
    let mut memory = [0u32; MEMORY_SIZE];

    for line in content.lines() {
        if let Some((addr, word)) = parse_snapshot_line(line) {
            memory[addr] = word;
        }
    }

    memory
}


pub fn parse_snapshot_line(line: &str) -> Option<(usize, u32)> {
    let no_comment = line.split(';').next()?.trim();

    if no_comment.is_empty() {
        return None;
    }

    let (addr_str, bits_str) = no_comment.split_once(':')?;

    let addr: usize = addr_str.trim().parse().ok()?;
    if addr >= MEMORY_SIZE {
        eprintln!("Indirizzo fuori memoria: {}", addr);
        process::exit(1);
    }

    let bits = bits_str.trim();
    if bits.len() != 32 {
        eprintln!("Snapshot non valido, attesi 32 bit: {}", bits);
        process::exit(1);
    }

    let mut word = 0u32;

    for (i, ch) in bits.chars().enumerate() {
        match ch {
            '0' => {}
            '1' => word |= 1 << i,
            _ => {
                eprintln!("Carattere non valido nello snapshot: {}", ch);
                process::exit(1);
            }
        }
    }

    Some((addr, word))
}