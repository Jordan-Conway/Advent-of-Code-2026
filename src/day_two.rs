use crate::circular_vector::CircularVectorIterator;

use std::{fs, io::Read};

pub fn question_1() {
    let chars = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let file_path = "./input/day-one-q-2.txt";
    let input = fs::read_to_string(file_path).unwrap();
    let instructions = input.chars();

    let mut pattern = CircularVectorIterator::from(chars.clone());

    let mut num_moves = 0;
    for instruction in instructions {
        num_moves += pattern.move_to_next(instruction);
    }

    println!("Moved {num_moves} moves");
}

pub fn question_2() {}
