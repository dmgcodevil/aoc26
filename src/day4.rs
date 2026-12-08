#[cfg(test)]
mod test {
    use super::*;
    use std::cmp::{max, min};
    use std::{collections::HashMap, fs};

    fn count(barcode: &str) -> u8 {
        let mut count = 0;
        for x in barcode.chars() {
            if x != '?' {
                count += 1;
            }
        }
        count
    }





    /*
       [......x.?.x..]
       [....][x.x.?..]
    */
    fn can_fit(chars: &mut Vec<char>, prefix_len: usize) -> bool {
        for i in 0..chars.len() {
            if chars[i % prefix_len] != chars[i] {
                if (chars[i % prefix_len] == '?') {
                    chars[i % prefix_len] = chars[i];
                } else if chars[i] == '?' {
                    chars[i] =  chars[i % prefix_len];

                } else {
                    return false;
                }
            }
        }
        true
    }

    fn find_min(input: &str) -> usize {
        //let mut chars: Vec<char> = input.chars().collect();
        for i in 1..input.len() + 1 {
            let mut chars: Vec<char> = input.chars().collect();
            if (can_fit(&mut chars, i)) {
                // println!("{:?}", chars);
                return i;
            }
        }
        panic!()
    }

    #[test]
    fn test1() {
        let input: String = fs::read_to_string("./src/day4")
            .unwrap()
            .lines()
            // .map(String::from)
            .collect();

        let mut answer = 0;
        let mut cache: HashMap<String, usize> = HashMap::new();

        answer += find_min(&input);
        println!("{:?}", answer);
    }
}
