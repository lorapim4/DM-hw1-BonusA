#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Set {
    bits: Vec<u64>,
    size: usize,
}
impl Set {
    pub fn new(size: usize) -> Self {
        Self {
            bits: vec![0; size.div_ceil(64)],
            size,
        }
    }
    pub fn size(&self) -> usize {
        self.size
    }
    pub fn from_indices(size: usize, indices: &[usize]) -> Self {
        let mut set = Self::new(size);
        for &index in indices {
            assert!(index < size);
            set.insert(index);
        }
        set
    }
    pub fn insert(&mut self, index: usize) {
        assert!(index < self.size);
        self.bits[index / 64] |= 1u64 << (index % 64);
    }
    pub fn contains(&self, index: usize) -> bool {
        assert!(index < self.size);
        (self.bits[index / 64] & (1u64 << (index % 64))) != 0
    }
    pub fn union(&self, other: &Self) -> Self {
        self.check_size(other);
        let mut result = Self::new(self.size);
        for i in 0..self.bits.len() {
            result.bits[i] = self.bits[i] | other.bits[i];
        }

        result
    }
    pub fn intersection(&self, other: &Self) -> Self {
        self.check_size(other);
        let mut result = Self::new(self.size);
        for i in 0..self.bits.len() {
            result.bits[i] = self.bits[i] & other.bits[i];
        }
        result
    }
    pub fn difference(&self, other: &Self) -> Self {
        self.check_size(other);
        let mut result = Self::new(self.size);
        for i in 0..self.bits.len() {
            result.bits[i] = self.bits[i] & !other.bits[i];
        }
        result
    }
    pub fn symmetric_difference(&self, other: &Self) -> Self {
        self.check_size(other);
        let mut result = Self::new(self.size);
        for i in 0..self.bits.len() {
            result.bits[i] = self.bits[i] ^ other.bits[i];
        }
        result
    }
    pub fn complement(&self) -> Self {
        let mut result = Self::new(self.size);
        for i in 0..self.bits.len() {
            result.bits[i] = !self.bits[i];
        }
        result.clear_extra_bits();
        result
    }
    pub fn is_subset(&self, other: &Self) -> bool {
        self.check_size(other);
        for i in 0..self.bits.len() {
            if self.bits[i] & !other.bits[i] != 0 {
                return false;
            }
        }
        true
    }
    pub fn cardinality(&self) -> usize {
        self.bits
            .iter()
            .map(|word| word.count_ones() as usize)
            .sum()
    }
    pub fn power_set(&self) -> Option<Vec<Self>> {
        let elements: Vec<usize> = (0..self.size).filter(|&i| self.contains(i)).collect();
        let count = 1usize.checked_shl(elements.len() as u32)?;
        let mut result = Vec::with_capacity(count);
        for mask in 0..count {
            let mut subset = Self::new(self.size);
            for (i, &element) in elements.iter().enumerate() {
                if mask & (1usize << i) != 0 {
                    subset.insert(element);
                }
            }
            result.push(subset);
        }
        Some(result)
    }
    pub fn elements(&self) -> Vec<usize> {
        (0..self.size).filter(|&i| self.contains(i)).collect()
    }
    fn check_size(&self, other: &Self) {
        assert_eq!(self.size, other.size);
    }
    fn clear_extra_bits(&mut self) {
        let remainder = self.size % 64;
        if remainder != 0 {
            let last = self.bits.len() - 1;
            self.bits[last] &= (1u64 << remainder) - 1;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::Set;

    #[test]
    fn union_works() {
        let a = Set::from_indices(5, &[0, 2]);
        let b = Set::from_indices(5, &[1, 2]);
        assert_eq!(a.union(&b).elements(), vec![0, 1, 2]);
    }

    #[test]
    fn intersection_works() {
        let a = Set::from_indices(5, &[0, 2]);
        let b = Set::from_indices(5, &[1, 2]);
        assert_eq!(a.intersection(&b).elements(), vec![2]);
    }

    #[test]
    fn difference_works() {
        let a = Set::from_indices(5, &[0, 2, 4]);
        let b = Set::from_indices(5, &[2, 3]);
        assert_eq!(a.difference(&b).elements(), vec![0, 4]);
    }

    #[test]
    fn symmetric_difference_works() {
        let a = Set::from_indices(5, &[0, 2]);
        let b = Set::from_indices(5, &[1, 2]);
        assert_eq!(a.symmetric_difference(&b).elements(), vec![0, 1]);
    }

    #[test]
    fn complement_works() {
        let a = Set::from_indices(5, &[0, 2, 4]);
        assert_eq!(a.complement().elements(), vec![1, 3]);
    }

    #[test]
    fn subset_works() {
        let a = Set::from_indices(5, &[1, 2]);
        let b = Set::from_indices(5, &[0, 1, 2, 3]);
        assert!(a.is_subset(&b));
    }

    #[test]
    fn cardinality_works() {
        let a = Set::from_indices(5, &[0, 2, 4]);
        assert_eq!(a.cardinality(), 3);
    }

    #[test]
    fn power_set_works() {
        let a = Set::from_indices(5, &[1, 3]);
        let power_set = a.power_set().unwrap();
        assert_eq!(power_set.len(), 4);
    }

    #[test]
    fn large_set_works() {
        let mut set = Set::new(130);
        set.insert(0);
        set.insert(64);
        set.insert(129);
        assert_eq!(set.cardinality(), 3);
    }

    #[test]
    fn empty_set_works() {
        let set = Set::new(0);
        assert_eq!(set.cardinality(), 0);
        assert_eq!(set.elements(), Vec::<usize>::new());
    }
}
