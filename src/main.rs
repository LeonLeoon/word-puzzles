//use std::io;
use std::io::BufRead;
use std::io::BufReader;
use std::fs::File;

fn main() {
    // Read in the words from the give file
    let words = match read_words() {
        Ok(words) => words,
        Err(err) => {
            eprintln!("Failed with {0}", err);
            return; // Do not proceed
        }
    };
    println!("Read in {0} words", words.len());

    
}

// Read the file "4-letter-words.txt"
fn read_words() -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let file = File::open("./src/4-letter-words.txt")?;
    let reader = BufReader::new(file);

    let mut words = Vec::new();
    for line in reader.lines() {
        words.push(line?);
    }

    Ok(words)
}