use crate::util::decode_hex;

const BASE_64_TABLE: [char; 64] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S',
    'T', 'U', 'V', 'W', 'X', 'Y', 'Z', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l',
    'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '0', '1', '2', '3', '4',
    '5', '6', '7', '8', '9', '+', '/',
];

pub fn print_base64(base64: &[u8]) {
    for i in base64 {
        if *i < 64 {
            print!("{}", BASE_64_TABLE[*i as usize]);
        } else {
            print!("=");
        }
    }
    println!("");
}

pub fn hex_to_base64(hex: &[u8], base64: &mut [u8]) -> Option<usize> {
    let mut offset_64 = 0;
    for i in (0..hex.len()).step_by(3) {
        base64[offset_64] = (hex[i] & 0xFC) >> 2;
        base64[offset_64 + 1] = ((hex[i] & 0x03) << 4) | ((hex[i + 1] & 0xF0) >> 4);
        base64[offset_64 + 2] = ((hex[i + 1] & 0x0F) << 2) | ((hex[i + 2] & 0xC0) >> 6);
        base64[offset_64 + 3] = hex[i + 2] & 0x3F;
        offset_64 += 4;
    }

    Some(offset_64)
}

pub fn challenge_1() {
    let base_string = String::from(
        "49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d",
    );

    let hex = decode_hex(base_string.as_str()).unwrap();
    println!("{:x?}", hex);

    let mut base64 = [0_u8; 256];

    let len = hex_to_base64(hex.as_slice(), &mut base64).unwrap();

    println!("{:?}", &base64[0..len]);

    print_base64(&base64[0..len]);
}
