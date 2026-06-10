use std::fs::File;
use std::io::{BufReader, Read};


fn main() {

    println!("This is a simple RLE compression and decompression program.");
    println!("It reads data from 'hello.txt', compresses it using RLE, and writes the compressed data to 'compressed.txt'.");
    println!("Then it reads the compressed data, decompresses it, and writes the original data back to 'hello.txt'.");
    println!("choose the option");
    println!("1. Compress");
    println!("2. Decompress");
    let mut choice = String::new();
    std::io::stdin().read_line(&mut choice).unwrap();
    if choice.trim() == "1"{
            let file= File::open("hello.txt").unwrap();
    let mut reader_buffer = BufReader::new(file);

    let mut raw : Vec<u8> = Vec::new();
    reader_buffer.read_to_end(&mut raw).unwrap();

    println!("main Data: {:?}", raw.len());

    let newarr = encode(raw);

    std::fs::write("compressed.txt", &newarr).unwrap();

    println!("Compressed Pixel Data: {:?}", newarr.len());
    
    }
    else if choice.trim() == "2"{
        
    let compfile= File::open("compressed.txt").unwrap();
    let mut comp_reader_buffer = BufReader::new(compfile);

    let mut comp_raw : Vec<u8> = Vec::new();
    comp_reader_buffer.read_to_end(&mut comp_raw).unwrap();
    let comp_main_raw: &[u8] = &comp_raw[..];

    let decomp_arr = decode(comp_main_raw);
    std::fs::write("hello.txt", &decomp_arr).unwrap();

    }
    else{
        print!("Invalid choice. Please choose either 1 or 2.");
    };

}

fn encode(raw: Vec<u8>)-> Vec<u8>{
    let mut newarr : Vec<u8> = Vec::new();
    let mut counter: u8 = 0;

    let pixdata: &[u8] = &raw[..];
    let mut prev: u8 =raw[0];
    for byte in  pixdata {
        if prev == *byte{
            counter += 1;
            continue;
        }
        else{
            if counter > 3{
                newarr.push(255);
                newarr.push(prev);
                newarr.push(counter);
            } else {
                for _ in 0..counter {
                    newarr.push(prev);
                }
            }
            prev = *byte;
            counter = 0;
        }
        newarr.push(prev);
    }
    if counter > 3{
            newarr.push(255);
            newarr.push(prev);
            newarr.push(counter);
            }
    else if counter > 1{
        for _ in 0..counter {
            newarr.push(prev);
        }
            };
    
    return newarr;
}

fn decode(comp_main_raw: &[u8])-> Vec<u8>{   
    let mut comp_newarr: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < comp_main_raw.len() {
        if comp_main_raw[i] == 255 {
            let byte_val = comp_main_raw[i + 1];
            let count = comp_main_raw[i + 2];
            for _i in 0..count {
                comp_newarr.push(byte_val);
            }
            i += 3;
        } else {
            comp_newarr.push(comp_main_raw[i]);
            i += 1;
        }
    }
    return comp_newarr;
}