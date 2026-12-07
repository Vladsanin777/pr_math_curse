pub trait Heap {
    fn heap_sort(&mut self);
}

impl<T> HeapExt for [T]
where
    T: PartialOrd + Copy,
{
    fn heap_sort(&mut self) {
        let size = self.len();

        for current in (0..size / 2).rev() {
            self.heapify(size, current);
        }

        for current in (0..size).rev() {
            self.swap(0, current);

            self.heapify(current, 0);
        }
    }
}

trait HeapInternal {
    fn heapify(&mut self, size: usize, current: usize);
}

impl<T> HeapInternal for [T]
where
    T: PartialOrd + Copy,
{
    fn heapify(&mut self, size: usize, current: usize) {
        let mut largest = current;
        let left = 2 * current + 1;
        let right = 2 * current + 2;

        if left < size && self[left] > self[largest] {
            largest = left;
        }

        if right < size && self[right] > self[largest] {
            largest = right;
        }

        if largest != current {
            self.swap(current, largest);

            self.heapify(size, largest);
        }
    }
}
