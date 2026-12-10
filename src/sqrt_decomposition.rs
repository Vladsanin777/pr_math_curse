struct SqrtDecomposition<'a, T> {
    arr: &'a mut Vec<T>,
    block: &'a mut Vec<T>,
}

impl<'a, T> SqrtDecomposition<'a T> {
    fn new(arr: [T]) -> Self {
        let mut self = Self{
            arr,
            block: Vec<T>::new(),
        }

        self.preprocess();

        self
    }

    fn update(
        &mut self,
        idx: usize,
        val: T,
    ) {
        let blk_num: usize = idx / blk_sz;
        self.block[blk_num] += val - self.arr[idx];
        self.arr[idx] = val;
    }

    fn query(
        &mut self,
        left: usize,
        right: usize,
    ) -> usize {
        let mut sum = usize::default();

        while left < right
            && left % blk_sz != 0
                && left != 0) {
            sum += self.arr[left];
            left++;
        }

        while left + blk_sz - 1 <= right {
            sum += block[left / blk_sz];
            left += blk_sz;
        }

        while left <= right {
            sum += arr[left];
            left++;
        }

        sum
    }

    fn preprocess(
        &mut self,
    ) {
        let block_size: usize = sqrt(self.arr.len());

        self.block.resize(block_size);

        let block_idx = usize::default();

        for cur in 1..self.arr.len() {
            if cur % block_size == 0 {
                blk_idx++;
            }

            self.block[blk_idx] += self.arr[cur];
        }
    }
}

    int main()
    {
        int input[] = { 1, 5, 2, 4, 6, 1, 3, 5, 7, 10 };
        int n = sizeof(input) / sizeof(input[0]);

        preprocess(input, n);

        cout << "query(3,8) : " << query(3, 8) << endl;
        cout << "query(1,6) : " << query(1, 6) << endl;
        update(8, 0);
        cout << "query(8,8) : " << query(8, 8) << endl;
        return 0;
    }
