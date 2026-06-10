use std::fs::File;
use std::io::{BufReader, Read};


fn main() {
    let file= File::open("hello.txt").unwrap();
    let mut reader_buffer = BufReader::new(file);

    let mut raw : Vec<u8> = Vec::new();
    reader_buffer.read_to_end(&mut raw).unwrap();
    let pixdata: &[u8] = &raw[1..];
    println!("Pixel Data: {:?}", raw.len());


    let mut newarr : Vec<u8> = Vec::new();
    let mut counter: u8 = 1;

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
            }
            prev = *byte;
            counter = 1;
        }
        newarr.push(prev);
    }
    if counter > 3{
            newarr.push(255);
            newarr.push(prev);
            newarr.push(counter);
            };

    std::fs::write("compressed.txt", &newarr).unwrap();
    println!("Compressed Pixel Data: {:?}", newarr.len());

    let compfile= File::open("compressed.txt").unwrap();
    let mut comp_reader_buffer = BufReader::new(compfile);

    let mut comp_raw : Vec<u8> = Vec::new();
    comp_reader_buffer.read_to_end(&mut comp_raw).unwrap();
    let comp_pixdata: &[u8] = &comp_raw[1..];

    let mut comp_newarr : Vec<u8> = Vec::new();
    for byte in comp_pixdata{
        if byte == &255{
            for _i in 0..comp_pixdata[comp_pixdata.iter().position(|x| x == byte).unwrap() + 2]{
                comp_newarr.push(comp_pixdata[comp_pixdata.iter().position(|x| x == byte).unwrap() + 1]);
            }
            continue;
        }   
        comp_newarr.push(*byte);
    }


}

fn encode(raw: Vec<u8>)-> Vec<u8>{
    let mut newarr : Vec<u8> = Vec::new();
    let mut counter: u8 = 1;
    let pixdata: &[u8] = &raw[1..];
    let mut prev: u8 =raw[0];
    println!("main Data: {:?}", raw.len());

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
            }
            prev = *byte;
            counter = 1;
        }
        newarr.push(prev);
    }
    if counter > 3{
            newarr.push(255);
            newarr.push(prev);
            newarr.push(counter);
            };
    return newarr;
}
