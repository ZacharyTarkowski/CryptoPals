use crate::challenge_2::fixed_xor;
use crate::util::decode_hex;

const CHAR_FREQ_TABLE: [u32; 256] = {
    let mut arr = [0; 256];
    arr[b'A' as usize] = 834;
    arr[b'B' as usize] = 154;
    arr[b'C' as usize] = 273;
    arr[b'D' as usize] = 414;
    arr[b'E' as usize] = 1260;
    arr[b'F' as usize] = 203;
    arr[b'G' as usize] = 192;
    arr[b'H' as usize] = 611;
    arr[b'I' as usize] = 671;
    arr[b'J' as usize] = 023;
    arr[b'K' as usize] = 087;
    arr[b'L' as usize] = 424;
    arr[b'M' as usize] = 253;
    arr[b'N' as usize] = 680;
    arr[b'O' as usize] = 770;
    arr[b'P' as usize] = 166;
    arr[b'Q' as usize] = 009;
    arr[b'R' as usize] = 568;
    arr[b'S' as usize] = 611;
    arr[b'T' as usize] = 937;
    arr[b'U' as usize] = 285;
    arr[b'V' as usize] = 106;
    arr[b'W' as usize] = 234;
    arr[b'X' as usize] = 020;
    arr[b'Y' as usize] = 204;
    arr[b'Z' as usize] = 006;

    // Lowercase
    arr[b'a' as usize] = 834;
    arr[b'b' as usize] = 154;
    arr[b'c' as usize] = 273;
    arr[b'd' as usize] = 414;
    arr[b'e' as usize] = 1260;
    arr[b'f' as usize] = 203;
    arr[b'g' as usize] = 192;
    arr[b'h' as usize] = 611;
    arr[b'i' as usize] = 671;
    arr[b'j' as usize] = 023;
    arr[b'k' as usize] = 087;
    arr[b'l' as usize] = 424;
    arr[b'm' as usize] = 253;
    arr[b'n' as usize] = 680;
    arr[b'o' as usize] = 770;
    arr[b'p' as usize] = 166;
    arr[b'q' as usize] = 009;
    arr[b'r' as usize] = 568;
    arr[b's' as usize] = 611;
    arr[b't' as usize] = 937;
    arr[b'u' as usize] = 285;
    arr[b'v' as usize] = 106;
    arr[b'w' as usize] = 234;
    arr[b'x' as usize] = 020;
    arr[b'y' as usize] = 204;
    arr[b'z' as usize] = 006;

    // Numbers
    arr[b'0' as usize] = 000;
    arr[b'1' as usize] = 000;
    arr[b'2' as usize] = 000;
    arr[b'3' as usize] = 000;
    arr[b'4' as usize] = 000;
    arr[b'5' as usize] = 000;
    arr[b'6' as usize] = 000;
    arr[b'7' as usize] = 000;
    arr[b'8' as usize] = 000;
    arr[b'9' as usize] = 000;

    // Special char
    arr[b' ' as usize] = 1900; // https://web.archive.org/web/20170918020907/http://www.data-compression.com/english.html

    arr
};

pub fn score_english(buf: &[u8]) -> u32 {
    let mut score = 0;
    for i in buf {
        score += CHAR_FREQ_TABLE[*i as usize];
    }
    score
}

pub fn challenge_3() {
    let hex_str =
        decode_hex("1b37373331363f78151b7f2b783431333d78397828372d363c78373e783a393b3736").unwrap();
    let hex = hex_str.as_slice();

    let mut high_score = 0;
    let mut score_char = 0;
    let mut high_score_buf = [0_u8; 256];

    for c in b'A'..=b'Z' {
        let buf = [c; 256];
        let mut outbuf = [0_u8; 256];

        let buf_slice = &buf[0..hex.len()];
        let outbuf_slice = &mut outbuf[0..hex.len()];
        fixed_xor(buf_slice, hex, outbuf_slice).unwrap();

        let score = score_english(outbuf_slice);
        if score > high_score {
            high_score = score;
            score_char = c;
            high_score_buf.copy_from_slice(&outbuf);
        }
    }

    println!("Score {} {}", high_score, score_char as char);
    println!("{}", String::from_utf8_lossy(&high_score_buf[0..hex.len()]));
}
