use crate::circular_vector::CircularVectorIterator;

use std::{collections::HashMap, fs};

const CHARS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

pub fn question_1() {
    let file_path = "./input/day-two-q-1.txt";
    let input = fs::read_to_string(file_path).unwrap();
    let instructions = input.chars();
    let mut pattern = CircularVectorIterator::from(CHARS.into());

    let mut num_moves = 0;
    for instruction in instructions {
        num_moves += pattern.move_to_next(instruction);
    }

    println!("Moved {num_moves} moves");
}

pub fn question_2() {
    let file_path = "./input/day-two-q-1.txt";
    let input = fs::read_to_string(file_path).unwrap();
    let instructions = input.chars();

    let mut char_counts: HashMap<char, u32> = HashMap::new();

    for instruction in instructions {
        *char_counts.entry(instruction).or_insert(0) += 1;
    }

    let order = [0, 5, 4, 3, 2, 1].iter().peekable();
    let mut num_moves = 0;
    let mut num_chars_no_count = 0;

    for index in order {
        let curr_char = CHARS[*index];
        let counts = char_counts.get(&curr_char).unwrap_or(&0);

        if *counts == 0 {
            num_chars_no_count += 1;
            continue;
        }

        num_moves += counts * 6; // 6 moves to do a complete lap
        if *index != 0 {
            num_moves -= 1; // The first move onto each
        }
    }

    num_moves -= num_chars_no_count; // Any chars with no instances reduce the number of moves by 1

    println!("Moved {num_moves} moves");
}
