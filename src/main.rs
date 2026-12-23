//use std::io;
use std::io::BufRead;
use std::io::BufReader;
use std::fs::File;
use std::collections::HashMap;
use std::thread::current;

#[derive(Default, Debug)]
struct TrieNode {
    children: HashMap<char, TrieNode>,
    is_word: bool,
}

#[derive(Default, Debug)]
struct Trie {
    root: TrieNode,
}

impl Trie {
    fn new() -> Self {
        Trie {
            root: TrieNode::default(),
        }
    }

    fn insert(&mut self, word: &str) {
        let mut current_node = &mut self.root;
        for c in word.chars() {
            current_node = current_node.children.entry(c).or_default();
        }
        current_node.is_word = true;
    }

    fn contains(&self, word: &str) -> bool {
        let mut current_node = &self.root;
        for c in word.chars() {
            match current_node.children.get(&c) {
                Some(node) => current_node = node,
                None => return false,
            }
        }
        current_node.is_word
    }
}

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