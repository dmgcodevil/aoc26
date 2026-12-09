#[cfg(test)]
mod test {
    use super::*;
    use crate::day5::test::Op::Enter;
    use std::collections::{HashSet, LinkedList};

    #[derive(Debug, Copy, Clone)]
    enum Op {
        Enter { n: char },
        Mut { n: char },
        Div { n: char },
        Rn { a: char, b: char },
        Oct,
        Bksp,
    }

    fn parse_op(s: &str) -> Op {
        let inner = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap();
        if "oct".eq(inner) {
            Op::Oct
        } else if "bksp".eq(inner) {
            Op::Bksp
        } else if inner.len() == 1 {
            Op::Enter {
                n: inner.chars().nth(0).unwrap(),
            }
        } else if inner.len() == 2 && inner.chars().nth(0).unwrap() == '*' {
            Op::Mut {
                n: inner.chars().nth(1).unwrap(),
            }
        } else if inner.len() == 2 && inner.chars().nth(0).unwrap() == '/' {
            Op::Div {
                n: inner.chars().nth(1).unwrap(),
            }
        } else if inner.len() == 4 && &inner[1..inner.len() - 1] == "->" {
            // let first = inner[0..1].to_string();
            // let second = inner[3..].to_string();
            Op::Rn {
                a: inner.chars().nth(0).unwrap(),
                b: inner.chars().nth(3).unwrap(),
            }
        } else {
            unreachable!()
        }
    }

    fn is_zero(buff: &str) -> bool {
        buff.len() == 1 && buff.parse::<u32>().unwrap() == 0
    }

    fn apply(buff: &str, op: &Op) -> String {
        match op {
            Op::Enter { n } => {
                if is_zero(buff) {
                    format!("{}", n)
                } else {
                    format!("{}{}", buff, n)
                }
            }
            Op::Mut { n } => {
                if is_zero(buff) {
                    String::from("0")
                } else {
                    let res: u64 = buff.parse::<u64>().unwrap() * n.to_digit(10).unwrap() as u64;
                    res.to_string()
                }
            }
            Op::Div { n } => {
                if is_zero(buff) {
                    String::from("0")
                } else {
                    let res: u64 = buff.parse::<u64>().unwrap() / n.to_digit(10).unwrap() as u64;
                    res.to_string()
                }
            }
            Op::Rn { a, b } => buff.chars().map(|c| if c == *a { *b } else { c }).collect(),
            Op::Oct => {
                let n: u64 = buff.parse::<u64>().unwrap();
                format!("{:o}", n)
            }
            Op::Bksp => {
                if buff.len() == 1 {
                    String::from("0")
                } else {
                    let end = buff.len() - buff.chars().last().map(|c| c.len_utf8()).unwrap();
                    buff[..end].to_string()
                }
            }
        }
    }

    fn solve() {
        let buttons_str = "[*5] [6] [0->9] [/3] [1->9] [bksp] [oct] [*6] [7]";
        let buttons: Vec<Op> = buttons_str.split(" ").map(|s| parse_op(s)).collect();
        let mut queue: LinkedList<String> = LinkedList::new();
        queue.push_back("0".to_string());
        let mut all: HashSet<String> = HashSet::new();
        while !queue.is_empty() {
            let mut size = queue.len();
            while size > 0 {
                let x = queue.pop_front().unwrap();
                for button in &buttons {
                    let next = apply(&x, button);
                    if next.len() <= 4 && all.insert(next.clone()) {
                        queue.push_back(next)
                    }
                }
                size -= 1;
            }
        }
        println!("{:?}", all.len());
        let res: u64 = all.iter().fold(0, |a, b| a + b.parse::<u64>().unwrap());
        println!("{:?}", res);
    }

    #[test]
    fn test1() {
        let buttons_str = "[*5] [6] [0->9] [/3] [1->9] [bksp] [oct] [*6] [7]";

        // parse_op("[1->9]");
        let buttons: Vec<Op> = buttons_str.split(" ").map(|s| parse_op(s)).collect();
        let mut nums: HashSet<String> = HashSet::new();
        // let mut nums: Vec<String> = Vec::new();

        for x in &buttons {
            let x_buff = apply("0", x);
            for y in &buttons {
                let y_buff = apply(&x_buff, y);
                nums.insert(y_buff.to_string());

                for z in &buttons {
                    let z_buff = apply(&y_buff, z);
                    nums.insert(z_buff.to_string());
                }
            }
        }

        println!("{:?}", nums);

        let nums2: Vec<u32> = nums
            .iter()
            .map(|s| if s.is_empty() { 0 } else { s.parse().unwrap() })
            .collect();
        let res = nums2.iter().fold(0, |a, b| a + b);
        println!("res={:?}", res);
        println!("{:?}", format!("{:o}", 0));
    }

    #[test]
    fn test2() {
        solve();
    }
}
