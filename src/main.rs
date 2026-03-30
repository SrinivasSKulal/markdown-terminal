use std::path::Path;
use std::{
    fs::File,
    io::{self, BufRead},
};

fn main() {
    if let Ok(lines) = read_lines("./test.md") {
        for line in lines.map_while(Result::ok) {
            parse(line);
        }
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn parse(line: String) {
    let mut chars = line.chars();
    // println!("{:?}", chars);
    match chars.next() {
        Some(x) => {
            if !x.is_alphabetic() || !x.is_whitespace() {
                println!("{}", line);
            }
        }
        None => {
            println!("");
        }
    }
    // if Some(x) == line.find("#") {
    //     let result = line.split_off(x);
    //     println!("{}", result);
    // }
    //
}
