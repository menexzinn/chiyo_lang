use std::env;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};

use super::error::Error;

pub fn read_file_by_input() -> String {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        Error::panic("ERROR: incorrect number of arguments provided, expected a file");
    }

    let filename = &args[1];
    let Ok(file) = File::open(filename) else {
        Error::panic(format!("ERROR: could not open file {filename}"));
        unreachable!();
    };
    let mut reader = BufReader::new(file);

    let mut input = String::new();
    if let Err(_) = reader.read_to_string(&mut input) {
        Error::panic(format!("ERROR: could not read file {filename}"));
    }
    input
}

pub fn write_string_to_file(filename: &str, output: String) {
    let Ok(file) = File::create(filename) else {
        Error::panic(format!("ERROR: failed to create file {filename}"));
        unreachable!();
    };

    let mut writer = BufWriter::new(file);

    if let Err(_) = write!(writer, "{}", output) {
        Error::panic("Couldn't write file");
    }
}
