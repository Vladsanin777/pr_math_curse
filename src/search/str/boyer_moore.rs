use std::cmp::max;


pub trait BoyerMoore {
    fn boyer_moore_search(
        &self,
        key: &str,
    ) -> Vec<usize>;
}

impl BoyerMoore for str {
    fn boyer_moore_search(
        &self,
        key: &str,
    ) -> Vec<usize> {
        let src = self.as_bytes();
        let dst = key.as_bytes();

        let badchar = dst.bad_char_heuristic();

        let mut shift: usize = 0;

        let mut ans: Vec<usize> = Vec::new();

        while shift <= src.len() - dst.len() {
            let mut tmp: usize = dst.len() - 1;

            while tmp != usize::MAX
                && dst[tmp] == src[shift + tmp] {
                tmp = tmp.wrapping_sub(1);
            }

            if tmp == usize::MAX {
                ans.push(shift);

                shift += if shift + dst.len() < src.len() {
                    match  badchar[src[shift + dst.len()] as usize] {
                        Some(idx) => dst.len() - idx,
                        None => dst.len() + 1,
                    }
                } else {
                    1
                }
            } else {
                shift += match badchar[src[shift + tmp] as usize] {
                    Some(idx) => max(1, tmp.saturating_sub(idx)),
                    None => tmp + 1,
                }
            }
        }

        ans
    }
}

trait Heuristic {
    fn bad_char_heuristic(
        &self,
    ) -> [Option<usize>; 256];
}

impl Heuristic for [u8] {
    fn bad_char_heuristic(
        &self,
    ) -> [Option<usize>; 256] {
        let mut badchar = [None; 256];

        for (cur, &byte) in self.iter().enumerate() {
            badchar[byte as usize] = Some(cur);
        }

        badchar
    }
}
