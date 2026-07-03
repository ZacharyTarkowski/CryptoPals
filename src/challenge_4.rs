use std::fs::File;
use std::io;
use std::io::prelude::*;

use crate::challenge_2::fixed_xor;
use crate::challenge_3::score_english;
use crate::util::decode_hex;

pub fn check_single_letter_xor(buf: &[u8]) -> (u32, u8) {
    let mut high_score = 0;
    let mut score_char = 0;

    for c in 0..=127 {
        let char_buf = {
            let mut tmp = buf.to_vec();
            tmp.fill(c);
            tmp
        };

        let mut outbuf = buf.to_vec();

        fixed_xor(buf, char_buf.as_slice(), &mut outbuf).unwrap();

        let score = score_english(&outbuf);
        if score > high_score {
            high_score = score;
            score_char = c;
        }
    }
    (high_score, score_char)
}

pub fn challenge_4() {
    let file_path = "src/challenge_4_data.txt";
    let file = File::open(file_path).unwrap();
    let lines = io::BufReader::new(file).lines();

    let mut high_score = 0;
    let mut score_char = 0;
    let mut score_line = String::new();

    for line in lines {
        let line = line.unwrap();
        let hex_str = decode_hex(line.as_str().trim()).unwrap();
        let hex = hex_str.as_slice();

        let (score, c) = check_single_letter_xor(hex);
        if score > high_score {
            high_score = score;
            score_char = c;
            score_line = line.clone();
        }
    }

    let hex_str = decode_hex(score_line.as_str()).unwrap();
    let hex = hex_str.as_slice();
    let char_buf = {
        let mut tmp = hex.to_vec();
        tmp.fill(score_char as u8);
        tmp
    };
    let mut outbuf = hex.to_vec();
    fixed_xor(hex, char_buf.as_slice(), &mut outbuf).unwrap();

    println!("Score {} {}", high_score, score_char);
    println!("{}", String::from_utf8_lossy(&outbuf[0..hex.len()]));
}
