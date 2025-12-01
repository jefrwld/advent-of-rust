use std::fs;

pub fn main() {
    let file_path = "src/inputfiles/day_one_input.txt"; 
    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");
    
    let mut start: i32 = 50;
    let mut answer: i32 = 0;
    
    for line in contents.lines() {
        if line.is_empty() {
            continue;
        }
        
        let direction = line.chars().next().unwrap();
        let number: i32 = line[1..].parse().expect("number could not be parsed");
        
        if direction == 'R' {
            start = (start + number) % 100;
            dbg!(number, start);
            if start == 0 {
                answer += 1;
            }
        }
        
        if direction == 'L' {
            start = (start - number).rem_euclid(100);
            dbg!(number, start);
            if start == 0 {
                answer += 1;
            }
        }
    }
    
    dbg!(answer);
}
