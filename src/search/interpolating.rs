pub trait Interpolating<T> {
    fn interpolating_search(
        &self,
        key: T,
    ) -> Option<usize>;
}

impl<T> Interpolating<T> for [T]
where
    T: Copy + Ord + Into<i128>,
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
        let key_val: i128 = key.into();

        while low <= high && key >= self[low] && key <= self[high] {
            if self[low] == self[high] {
                return if self[low] == key { Some(low) } else { None };
            }

            let low_val: i128 = self[low].into();
            let high_val: i128 = self[high].into();

            let pos = low as i128
                + ((key_val - low_val) * (high - low) as i128) / (high_val - low_val);
            let middle = pos as usize;

            if self[middle] == key {
                return Some(middle);
            } else if self[middle] < key {
                low = middle + 1;
            } else {
                if middle == 0 {
                    return None;
                }
                high = middle - 1;
            }
        }

        None
    }
}
