use crate::challenge_1::{hex_to_base64, print_base64};
use crate::util::encode_hex;
use std::fs::File;
use std::io;
use std::io::BufRead;
use std::io::prelude::*;

const BASE_64_BYTE_LUT: [u8; 256] = {
    let mut arr = [0xFF; 256];
    arr[b'A' as usize] = 0;
    arr[b'B' as usize] = 1;
    arr[b'C' as usize] = 2;
    arr[b'D' as usize] = 3;
    arr[b'E' as usize] = 4;
    arr[b'F' as usize] = 5;
    arr[b'G' as usize] = 6;
    arr[b'H' as usize] = 7;
    arr[b'I' as usize] = 8;
    arr[b'J' as usize] = 9;
    arr[b'K' as usize] = 10;
    arr[b'L' as usize] = 11;
    arr[b'M' as usize] = 12;
    arr[b'N' as usize] = 13;
    arr[b'O' as usize] = 14;
    arr[b'P' as usize] = 15;
    arr[b'Q' as usize] = 16;
    arr[b'R' as usize] = 17;
    arr[b'S' as usize] = 18;
    arr[b'T' as usize] = 19;
    arr[b'U' as usize] = 20;
    arr[b'V' as usize] = 21;
    arr[b'W' as usize] = 22;
    arr[b'X' as usize] = 23;
    arr[b'Y' as usize] = 24;
    arr[b'Z' as usize] = 25;

    // Lower
    arr[b'a' as usize] = 26;
    arr[b'b' as usize] = 27;
    arr[b'c' as usize] = 28;
    arr[b'd' as usize] = 29;
    arr[b'e' as usize] = 30;
    arr[b'f' as usize] = 31;
    arr[b'g' as usize] = 32;
    arr[b'h' as usize] = 33;
    arr[b'i' as usize] = 34;
    arr[b'j' as usize] = 35;
    arr[b'k' as usize] = 36;
    arr[b'l' as usize] = 37;
    arr[b'm' as usize] = 38;
    arr[b'n' as usize] = 39;
    arr[b'o' as usize] = 40;
    arr[b'p' as usize] = 41;
    arr[b'q' as usize] = 42;
    arr[b'r' as usize] = 43;
    arr[b's' as usize] = 44;
    arr[b't' as usize] = 45;
    arr[b'u' as usize] = 46;
    arr[b'v' as usize] = 47;
    arr[b'w' as usize] = 48;
    arr[b'x' as usize] = 49;
    arr[b'y' as usize] = 50;
    arr[b'z' as usize] = 51;

    // Numbe
    arr[b'0' as usize] = 52;
    arr[b'1' as usize] = 53;
    arr[b'2' as usize] = 54;
    arr[b'3' as usize] = 55;
    arr[b'4' as usize] = 56;
    arr[b'5' as usize] = 57;
    arr[b'6' as usize] = 58;
    arr[b'7' as usize] = 59;
    arr[b'8' as usize] = 60;
    arr[b'9' as usize] = 61;

    // Special characters
    arr[b'+' as usize] = 62;
    arr[b'/' as usize] = 63;

    arr
};

pub fn convert_string_to_base64(str_data: &mut [u8]) {
    for i in str_data {
        *i = BASE_64_BYTE_LUT[*i as usize];
    }
}

pub fn hamming_distance(in1: &[u8], in2: &[u8]) -> u32 {
    assert!(in1.len() == in2.len());

    let mut result = 0;
    for i in 0..in1.len() {
        result += (in1[i] ^ in2[i]).count_ones();
    }

    result
}

pub fn base64_to_hex(base64: &[u8], hex: &mut [u8]) -> Option<usize> {
    let mut offset_hex = 0;
    for i in (0..base64.len()).step_by(4) {
        hex[offset_hex] = base64[i] << 2 | ((base64[i + 1] & 0x30) >> 4);
        hex[offset_hex + 1] = ((base64[i + 1] & 0x0F) << 4) | ((base64[i + 2] & 0x3C) >> 2);
        hex[offset_hex + 2] = ((base64[i + 2] & 0x03) << 6) | (base64[i + 3] & 0x3F);

        offset_hex += 3;
    }

    Some(offset_hex)
}

pub fn challenge_6() {
    let check1 = b"this is a test";
    let check2 = b"wokka wokka!!!";

    println!("{}", hamming_distance(check1, check2));

    let mut test_buf = [0_u8; 64];
    test_buf.copy_from_slice(b"SSdtIGtpbGxpbmcgeW91ciBicmFpbiBsaWtlIGEgcG9pc29ub3VzIG11c2hyb29t");
    convert_string_to_base64(&mut test_buf);
    println!("{:x?}", test_buf);

    let mut tmp_buf = [0_u8; 1024];
    let len = base64_to_hex(&test_buf, &mut tmp_buf).unwrap();

    println!("{:x?}", &tmp_buf[0..len]);

    let mut tmp_buf2 = [0_u8; 1024];
    let len = hex_to_base64(&tmp_buf[0..len], &mut tmp_buf2).unwrap();

    print_base64(&tmp_buf2[0..len]);

    // for key_size in 2..40 {
    //     let file_path = "src/challenge_6_data.txt";
    //     let mut file = File::open(file_path).unwrap();

    //     let mut buffer = [0u8; 1024];
    //     let mut buffer_hex = [0u8; 1024];

    //     let bytes_read = file.read(&mut buffer).unwrap();
    //     assert!(bytes_read == buffer.len());

    //     let bytes_decoded = base64_to_hex(&buffer, &mut buffer_hex).unwrap();

    //     assert!(key_size * 4 <= bytes_decoded);

    //     let mut avg_dist = 0;

    //     let chunk1 = &buffer_hex[0 * key_size..1 * key_size];
    //     let chunk2 = &buffer_hex[1 * key_size..2 * key_size];
    //     avg_dist += hamming_distance(chunk1, chunk2) / key_size as u32;
    //     println!("{:?} {:?} ", chunk1, chunk2);

    //     // for i in 0..4 {
    //     //     for j in 0..i {
    //     //         let chunk1 = &buffer[i * key_size..(i + 1) * key_size];
    //     //         let chunk2 = &buffer[j * key_size..(j + 1) * key_size];
    //     //         avg_dist += hamming_distance(chunk1, chunk2) / key_size as u32;
    //     //     }
    //     // }

    //     println!("Keysize : {} Avg Dist : {} ", key_size, avg_dist);
    // }
}
