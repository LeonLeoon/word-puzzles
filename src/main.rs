use std::io::BufRead;
use std::io::BufReader;
use std::fs::File;
use std::collections::BTreeMap;

#[derive(Default, Debug)]
struct TrieNode {
    children: BTreeMap<char, TrieNode>,
    prefix_count: usize,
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
            current_node.prefix_count += 1;
            current_node = current_node.children.entry(c).or_default();
        }
        current_node.is_word = true;
    }

    fn _contains(&self, word: &str) -> bool {
        let mut current_node = &self.root;
        for c in word.chars() {
            match current_node.children.get(&c) {
                Some(node) => current_node = node,
                None => return false,
            }
        }
        current_node.is_word
    }

    fn random_word(&self) -> String {
        let mut word = String::new();

        let total = self.root.prefix_count;
        let mut word_key = fastrand::usize(0..total-1);

        let mut current_node = &self.root;
        for _ in 0..4 {
            for(key, node) in current_node.children.iter() {
                if word_key < node.prefix_count || node.is_word{
                    word.push(*key);
                    current_node = node;
                    break;
                } else {
                    word_key -= node.prefix_count;
                }
            }
        }
        word
    }

    fn neighbors(&self, word: String) {
        // Starting at the root node
        let mut current_node = &self.root;
        let mut prefix = String::new();

        for (i, old) in word.char_indices() {
            let path = &word[i+old.len_utf8()..];
            println!("Checking pattern: {prefix}_{path}");

            // This will check it the remaining path is accessible
            // from the current node being checked.
            for (wild, node) in current_node.children.iter() {
                if old != *wild && self.path_explorer(node, path){
                    println!("{prefix}{wild}{path}")
                }
            }
            // After exhausting the layer progress the search
            match current_node.children.get(&old) {
                Some(node) => current_node = node,
                None => panic!("Something went wrong!"),
            }
            prefix.push(old);
        }
    }

    fn path_explorer(&self, mut current_node: &TrieNode, path: &str) -> bool {
        for c in path.chars() {
            match current_node.children.get(&c) {
                Some(node) => current_node = node,
                None => return false,
            }
        }
        return current_node.is_word;
    }
}

fn main() {
    // Read in the words from the given file
    let dict = match create_dict() {
        Ok(dict) => dict,
        Err(err) => {
            eprintln!("Failed with {0}", err);
            return; // Could not build dictionary
        }
    };

    // Start Word Bridge game
    word_bridge(&dict);
}

// Read the file "4-letter-words.txt" into dictionary
fn create_dict() -> Result<Trie, Box<dyn std::error::Error>> {
    let mut dict = Trie::new();

    let file = File::open("./src/4-letter-words.txt")?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        dict.insert(&line?);
    }

    Ok(dict)
}

fn word_bridge(dict: &Trie) {
    // Choose starting target word
    // This might result in the same START and END words beign chosen
    let start = dict.random_word();
    //let end = dict.random_word();

    // Build the solution tree
    println!("Neighbors of the start word {start}");
    dict.neighbors(start);
}