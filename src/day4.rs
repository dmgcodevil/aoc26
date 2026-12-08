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

    fn solve(chars: &mut Vec<char>, curr: usize, results: &mut HashMap<String, usize>) -> usize {
        let s: String = chars.iter().collect();
        if results.contains_key(&s) {
            // println!("cache hit");
            return *results.get(&s).unwrap();
        }
        if curr >= chars.len() {
            // println!("s = {:?}", s);

            let min_colors = find_min(&s);
            results.insert(s, min_colors);
            return min_colors;
        }

        let mut res: usize = 100000;
        let ch = chars[curr];
        if ch == '?' {
            for c in ['v', 'o', 'y', 'r', 'g', 'b'] {
                chars[curr] = c;
                let tmp = solve(chars, curr + 1, results);
                res = min(res, tmp);
            }
            chars[curr] = '?';
        } else {
            res = solve(chars, curr + 1, results);
        }
        results.insert(s, res);
        res
    }

    fn find_min(input: &str) -> usize {
        for i in 1..input.len() + 1 {
            let prefix = &input[0..i];
            if can_fit(prefix, input) {
                return i;
            }
        }
        unreachable!("find_min")
    }

    fn can_fit(prefix: &str, barcode: &str) -> bool {
        for i in 0..barcode.len() {
            if prefix.chars().nth(i % prefix.len()) != barcode.chars().nth(i) {
                return false;
            }
        }
        true
    }

    #[test]
    fn test1() {
        let input: Vec<String> = fs::read_to_string("./src/day4")
            .unwrap()
            .lines()
            .map(String::from)
            .collect();

        let mut answer = 0;
        let mut cache: HashMap<String, usize> = HashMap::new();

        for x in input {
            if count(&x) <= 1 {
                answer += 1;
            } else {
                let mut chars = x.chars().collect();
                answer += solve(&mut chars, 0, &mut cache);
            }
        }
        println!("{:?}", answer);
    }

    #[test]
    fn test2() {
        let mut cache: HashMap<String, usize> = HashMap::new();
        let s = "rgbrgbrgbr";
        let res = solve(&mut s.chars().collect(), 0, &mut cache);
        println!("res={:?}", res);
        println!("cache={:?}", cache);
        assert_eq!(res, 3)
    }
    #[test]
    fn test3() {
        let mut cache: HashMap<String, usize> = HashMap::new();
        let s = "?rv";
        let res = solve(&mut s.chars().collect(), 0, &mut cache);
        println!("res={:?}", res);
        println!("cache={:?}", cache);
        assert_eq!(res, 2)
    }
    #[test]
    fn test4() {
        let mut cache: HashMap<String, usize> = HashMap::new();
        let s = "o??v???y";
        let res = solve(&mut s.chars().collect(), 0, &mut cache);
        println!("res={:?}", res);
        // println!("cache={:?}", cache);
        assert_eq!(res, 5)
    }

    #[test]
    fn test_fit() {
        let mut cache: HashMap<String, usize> = HashMap::new();
        // let s = "ovyvo";
        let m = find_min("ovyvoovy");
        println!("m = {:?}", m);
    }
}
