#[cfg(test)]
mod test {
    use super::*;
    use std::fs;


    fn count(barcode: &Vec<u8>) -> u8 {
        let mut count = 0;
        for x in barcode {
            if *x != '?' as u8 {
                count += 1;
            }
        }
        count
    }

    #[test]
    fn test1() {
        let input: Vec<Vec<u8>> = fs::read_to_string("./src/day4")
            .unwrap()
            .lines()
            .map(|line| line.as_bytes().to_vec())
            .collect();

        let total = input.len();
        let mut oneshot = 0;

        for x in &input {
            if count(x) <= 1 {
                oneshot += 1;
            }
        }

        println!("total={:?}", total);
        println!("oneshot={:?}", oneshot);
        println!("total-oneshot={:?}", total - oneshot);
    }
}
