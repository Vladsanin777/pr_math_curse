pub trait Bracket {
    fn bracket_balance(
        &self
    ) -> bool;
}

impl Bracket for str {
    fn bracket_balance(
        &self
    ) -> bool {
        fn check(
            bytes: &[u8],
            balance: usize
        ) -> bool {
            match bytes {
                [] => balance == 0,
                [b'(', rest @ ..] => check(rest, balance + 1),
                [b')', rest @ ..] => balance > 0 && check(rest, balance - 1),
                [_, rest @ ..] => check(rest, balance),
            }
        }

        check(self.as_bytes(), 0)
    }
}
