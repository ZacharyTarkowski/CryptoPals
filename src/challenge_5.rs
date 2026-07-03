pub fn repeating_key_xor(input: &[u8], key: &[u8], output: &mut [u8]) {
    assert!(input.len() > key.len());
    assert!(input.len() <= output.len());

    let mut key_idx = 0;
    for i in 0..input.len() {
        output[i] = input[i] ^ key[key_idx];

        if key_idx >= key.len() - 1 {
            key_idx = 0;
        } else {
            key_idx += 1;
        }
    }
}

pub fn print_one_line(input: &[u8]) {
    for i in input {
        print!("{:02x}", *i)
    }
    println!("");
}

pub fn challenge_5() {
    //needed to insert the \n, the copy paste wasn't coming across right
    let input = b"Burning 'em, if you ain't quick and nimble\nI go crazy when I hear a cymbal";

    let key = b"ICE";

    let mut output = input.to_vec();
    output.fill(0);

    repeating_key_xor(input, key, output.as_mut_slice());

    // println!("{:x?}", output);
    print_one_line(output.as_slice());
}
