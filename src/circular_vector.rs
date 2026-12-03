use std::fmt::Debug;

pub struct CircularVectorIterator<T>
where
    T: Copy + PartialEq + Debug,
{
    data: Vec<T>,
    index: usize,
}

impl<T> CircularVectorIterator<T>
where
    T: Copy + PartialEq + Debug,
{
    pub fn from(data: Vec<T>) -> CircularVectorIterator<T> {
        CircularVectorIterator {
            data: data,
            index: 0,
        }
    }

    pub fn move_to_next(&mut self, val: T) -> usize {
        let mut num_moves: usize = 0;
        let max_moves = &self.data.len();

        while *max_moves >= num_moves {
            num_moves += 1;
            let curr = &self.next().unwrap();

            if *curr == val {
                break;
            }
        }

        if *max_moves < num_moves {
            panic!("Value {:?} not found", val);
        }

        return num_moves;
    }
}

impl<T> Iterator for CircularVectorIterator<T>
where
    T: Copy + PartialEq + Debug,
{
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        let length = self.data.len();

        self.index += 1;

        if self.index >= length {
            self.index -= length;
        };

        Some(self.data[self.index])
    }
}
