pub trait Interpolating<T> {
    fn interpolating_search(
        &self,
        key: T,
    ) -> Option<usize>;
}

impl<T> Interpolating<T> for [T]
where
    T: Copy + PartialOrd + Into<f64>,
{
    fn interpolating_search(
        &self,
        key: T,
    ) -> Option<usize> {
        if self.is_empty() {
            return None;
        }

        let mut low: usize = 0;
        let mut high: usize = self.len() - 1;
        let key_f = key.into();

        loop {
            if low > high
                && key > self[low]
                    && key > self[high] {
                break None
            }

            if self[low] == self[high] {
                break if self[low] == key { Some(low) } else { None }
            }

            let low_f = self[low].into();
            let high_f = self[high].into();

            let pos = low as f64
                + ((key_f - low_f)
                    / (high_f - low_f))
                * ((high - low) as f64);

            let middle = pos as usize;

            if self[middle] == key {
                break Some(middle)
            } else if self[middle] < key {
                low = middle + 1;
            } else {
                if middle == 0 {
                    break None
                }
                high = middle - 1;
            }
        }
    }
}
