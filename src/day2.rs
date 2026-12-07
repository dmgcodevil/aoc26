use std::fs;

fn solve(program: Vec<u8>) -> u32 {
    let pattern = "roygbv";
    let mut result = 0;
    let mut pos = 0;
    let mut pattern_idx: [u32; 25] = [0; 25];

    for (pos, ch) in pattern.chars().enumerate() {
        let i = (ch as u32 - 'a' as u32) as usize;
        pattern_idx[i] = pos as u32;
    }

    for color in program {
        let next = pattern_idx[(color as u32 - 'a' as u32) as usize];
        // println!("{:?} -> {:?}", color, next);
        if next <= pos {
            result += (pattern.len() as u32 - pos) + next;
        } else {
            result += (next - pos);
        }

        pos = next;
    }

    result
}

// position in 25 char array
fn codepoint(c: u8) -> usize {
    (c - 'a' as u8) as usize
}

fn solve2(program: Vec<u8>) -> u32 {
    let mut i = 0;
    let mut result: u32 = 0;
    let pattern = "roygbv";
    let mut remaining = program.len();

    let mut count_map: [usize; 25] = [0; 25]; // program char count
    for c in &program {
        count_map[codepoint(*c)] += 1;
    }

    println!("{:?}", count_map);

    while remaining > 0 {
        let code = codepoint(pattern.as_bytes()[i]);
        let count = count_map[code];
        if count > 0 {
            result += (count * pattern.len()) as u32;
            remaining -= count;
            count_map[code] = 0;
        }
        if remaining == 0 {
            break;
        }

        // we need to find farest
        let mut farest_pos = i;
        let mut farest_ch: u8 = 0;
        let mut dist = 0;
        for j in (1..pattern.len()) {
            let k = (i + j) % pattern.len();
            let cc = pattern.as_bytes()[k];
            if (count_map[codepoint(cc)] > 0) {
                farest_pos = k;
                farest_ch = cc;
                dist = j;
            }
        }
        // jump
        remaining -= 1;
        result += dist as u32;
        i = farest_pos;
        // eat
        count_map[codepoint(farest_ch)] -= 1;

        println!(" {:?}", result);
    }
    result
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(16, solve("obbvb".as_bytes().to_vec()));
        assert_eq!(11, solve("roygbv".as_bytes().to_vec()));
        assert_eq!(30, solve("vbgyor".as_bytes().to_vec()));
        assert_eq!(35, solve("vvvvvv".as_bytes().to_vec()));
        let input = fs::read_to_string("./src/day2")
            .unwrap()
            .as_bytes()
            .to_vec();
        let res = solve(input);
        println!("{:?}", res);
    }

    #[test]
    fn test2() {
        let input = fs::read_to_string("./src/day2")
            .unwrap()
            .as_bytes()
            .to_vec();
        let res = solve2(input);
        println!("{:?}", res);


        // println!("{:?}", codepoint('a' as u8));
        // println!("{:?}", codepoint('b' as u8));
        // println!("{:?}", codepoint('z' as u8));
        // assert_eq!(32, solve2("rybryb".as_bytes().to_vec()));
        // assert_eq!(33, solve2("vrvbvg".as_bytes().to_vec()));
        // assert_eq!(55, solve2("groovyyoyo".as_bytes().to_vec()));
        // assert_eq!(103, solve2("roygbvroygbvroygbv".as_bytes().to_vec()));
    }
}
