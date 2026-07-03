use crate::util::{decode_hex, encode_hex};

pub fn fixed_xor(buf1: &[u8], buf2: &[u8], outbuf: &mut [u8]) -> Option<()> {
    if buf1.len() == buf2.len() && buf1.len() == outbuf.len() {
        for i in 0..buf1.len() {
            outbuf[i] = buf1[i] ^ buf2[i];
        }
        Some(())
    } else {
        None
    }
}

pub fn challenge_2() {
    let buf1_str = decode_hex("1c0111001f010100061a024b53535009181c").unwrap();
    let buf1 = buf1_str.as_slice();

    let buf2_str = decode_hex("686974207468652062756c6c277320657965").unwrap();
    let buf2 = buf2_str.as_slice();

    let mut outbuf = [0_u8; 256];

    fixed_xor(buf1, buf2, &mut outbuf[0..buf1.len()]);

    println!("{:x?}", encode_hex(&outbuf[0..buf1.len()]));
}
